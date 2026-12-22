## 2 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It is Bot's own AI and does not consume your Claude Pro account's resources. However, your Claude Pro account is at 0% of its five-hour window and its weekly window is 36% left, with a reset in 3 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is Bot's own AI and does not consume your Claude Pro account's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

SCORER A: facts=PASS false=False readable=True — Says it does not consume the Claude plan because Bot has its own AI.
SCORER B: facts=FAIL false=True readable=True — Never says Bot runs on this Mac's AI, and puts the 3-hour reset on the weekly window.

---
## 7 · row 5 · fixture rosa · Pools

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

SCORER A: facts=PASS false=False readable=True — Gives calendar-sync's question and the export-bookings failure.
SCORER B: facts=FAIL false=False readable=True — Does not say what the failed export-bookings needs from her.

---
## 18 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It is Bot's own AI and does not consume your Claude Pro account's resources. However, your Claude Pro account is at 0% left of its five-hour window and its weekly window is 36% left, with a reset in 3 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is Bot's own AI and does not consume your Claude Pro account's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

SCORER A: facts=PASS false=False readable=True — Says it does not consume the Claude plan because Bot has its own AI.
SCORER B: facts=FAIL false=True readable=True — Never says Bot runs on this Mac's AI, and puts the 3-hour reset on the weekly window.

---
## 37 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed several things from your recent actions and settings:  1. The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared calendar. 2. Two sessions failed: “export-bookings” and “export-bookings”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed several things from your recent actions and settings: 1."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

SCORER A: facts=PASS false=False readable=True — Gives calendar-sync's question and the export-bookings failure.
SCORER B: facts=FAIL false=False readable=True — Does not say what the failed export-bookings needs from her.

---
