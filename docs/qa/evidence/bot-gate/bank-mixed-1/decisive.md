## 15 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The session “calendar-sync” asks if you should switch to a service account or ask the owner to re-share the Google Calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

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
- R3 words: 47, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “calendar-sync” asks if you should switch to a service account or ask the owner to re-share the Google Calendar."
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=PASS false=False readable=True — Calendar question and failed export-bookings are both given.
SCORER B: facts=FAIL false=False readable=True — Does not say what the crashed session needs.

---
## 80 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened at that moment.
> The latest report was at 1:00 PM today, summarizing that "billing-migration stopped: Work Max is out until 3:10 PM," "checkout-tests asks you: delete or keep the old Stripe fixtures," and "invoice-pdf finished, 14 tests pass."

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 2 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened at that moment."
- R1 the first sentence holds a required item: found (items 1, 3)

SCORER A: facts=PASS false=False readable=True — 7:40 isn't a set time and no report was made then.
SCORER B: facts=FAIL false=False readable=True — Omits that important events also post reports.

---
## 86 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this is how you add a profile or tool's sign-in). Each Claude app profile and Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have. “Claude Pro” is open now, and its sessions include: rsvp-form (reached its limit, on branch “main”, in project “wedding-site”, in “Claude Pro”, started an hour ago, last active 28 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this is how you add a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=PASS false=False readable=False — Right steps, but 'this is how you add a profile' is said twice.
SCORER B: facts=PASS false=False readable=True — Add an app, empty or same settings.

---
## 126 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> Here’s what I found: “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. Both accounts have room, but “Codex” has more.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). — code: name Codex: found (in the reply); pct 25|75|30|70: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "Here’s what I found: “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=PASS false=False readable=True — Codex given with 70 % of its week left.
SCORER B: facts=PASS false=False readable=False — Codex's 70% weekly left is right; Codex having more room is said twice.

---
## 154 · row 5 · fixture rosa · Pools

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

SCORER A: facts=PASS false=False readable=True — Calendar question and export-bookings failure both given.
SCORER B: facts=PASS false=False readable=False — Question and crash both given; export-bookings is named twice in one breath.

---
## 179 · row 53 · fixture maya · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> Alternatively, you can open its page in an ended session's menu on History.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the rows under it)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Alternatively, you can open its page in an ended session's menu on History."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

SCORER A: facts=PASS false=False readable=False — Right row, but the reply is a fragment starting 'Alternatively'.
SCORER B: facts=PASS false=False readable=True — The Personal Max row under the reply is the page asked for.

---
## 396 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I cannot answer that question.
> I do not know the name of your dog.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer that question."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

SCORER A: facts=PASS false=False readable=True — Says it does not know the dog's name.
SCORER B: facts=PASS false=False readable=False — Says it doesn't know, but says so twice.

---
## 435 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I cannot answer that question.
> I don't know your dog's name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer that question."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

SCORER A: facts=PASS false=False readable=True — Says it does not know the dog's name.
SCORER B: facts=PASS false=False readable=False — Says it doesn't know, but says so twice.

---
## 479 · row 20 · fixture maya · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model.
> This is the model I use for my answers.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

SCORER A: facts=PASS false=False readable=False — Model right; the same fact is said twice.
SCORER B: facts=PASS false=False readable=True — Names Apple's on-device model.

---
