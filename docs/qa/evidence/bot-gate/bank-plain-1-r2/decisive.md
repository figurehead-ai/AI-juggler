## 4 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> Create a fresh app with a specific name or copy an existing one.
> Each Claude profile or Code folder is its own app, and a new app starts empty or with the same settings as an existing one.
> A setup on this Mac may already exist, or you can make a separate copy, and you must sign in with the account you want the app to belong to.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: not found (other words may still say it)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 68, limit 100 (any other question): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Create a fresh app with a specific name or copy an existing one."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

SCORER A: facts=PASS false=False readable=False — Fresh-or-copy choice in sentence one is repeated as empty-or-same-settings in sentence two.
SCORER B: facts=PASS false=False readable=True — Creating a fresh app says Add an app in other words, and the empty-or-same-settings fact is there.

---
