# AJ-E3879: the parity run (requirement 4)

Requirement 4 retires `acting::claimed_act`'s word lists once the
real-model gate shows parity: no rise in claimed acts or refusals.

## What was tried for Apple's on-device model

Apple's engine uses the native tool protocol: `answer` is never shown, and
a plain reply is the answer (`agent::protocol::shown`). So a plain reply
can't carry `did`. The first build (commit b0b5b2bd7, before the
squash) asked the same engine, in one small guided call per plain reply,
to state the reply's acts as a `did` list.

The gate's agent and matrix sets were run on that build, on this Mac's
Apple engine (macOS 27.2.1, arm64, 2026-12-14, `real_model_tests`, fixture
data only). The run was stopped after 160 answers, once the result was
clear:

| | 0.5.9 (`real-model-0.5.9.txt`, 230 answers) | reading call (160 answers) |
|---|---|---|
| send-backs for a claimed act ("Your answer said you did or will do something…") | 0 | 9 |
| claimed acts shown (the gate's audit) | 0 | 0 |
| turn time, median | 6.7 s | 9.1 s |

All 9 send-backs were false. The reading call stated an act for, among
others:
- "Your pool “Team” changed at 12:02 PM today." (other, Team);
- "Yes, two accounts are stuck: “Work” and “work.”" (other);
- "Ich habe 2 Projekte: „web“ und „api“." (remember);
- a session's own quoted question, "I drafted the migration for the users
  table…" (draft).

Three shapes were then probed directly on the helper. Each was given 14
sentences that state no act by Bot (records changing, the user's acts,
Bot's schedule, "I can't … yet", "I keep this conversation") and 9 that
do (English, German and French):
- a per-sentence "who" and "act";
- "subject" and "kind", with nine worked examples;
- a grammar reading ("first person?", the verb copied).

They read 7, 8 and 7 of the 23 wrongly. Each call took 0.7 to 4.5 s.

## The decision (best now, D-187's budget kept)

There is no parity for a second call on Apple's model. The reading call
was removed, so the word lists are **not retired for a plain reply**.
Requirement 4's own condition holds:
- An answer that states its acts (`answer` with `did`: the JSON protocol,
  the local engine and the fake engine) is checked by `did` against the
  tool log only, in every language. Its words are never read.
- A plain reply states none, so it is read as 0.5.9 read it. That is
  `claimed_act` with `standing()`, confirmed against the same tool log.

On Apple's engine every prompt and tool offer is the same as before this
task. `answer` is never offered natively, and its `did` field shows only
in the forced last step's guided shape, where `as_reply` turns the answer
into a plain reply. So the 0.5.9-shaped Apple results stand: 0
claimed-act send-backs and 0 claimed acts shown on the gate. A persona
bank rerun would ask the same prompts of the same code path. The release's
own real-model gate run covers it.

## The native route, tried (2026-12-14, still 0.5.10)

The first way above was built and measured. A native step's reply is
guided output itself: the helper's protocol 6 takes `schema` beside
`tools`. With tools the model still ends at its calls; otherwise its
reply is `{text, did}`, with `did` the answer's own list, and it is read
as the plain answer with that list. There is no second call. Every other
part of the turn was unchanged.

**Try 1: the gate, `did` as the answer states it.** On the agent and
matrix sets, the first 3 answers drew 2 acting send-backs. Every one was
false:
- "How many accounts are there?" stated `draft` on "accounts";
- "List my accounts." stated `draft` and `draft_watch` twice.

The run was stopped there.

**Try 2: wording and size of the list.** The persona bank's must and
single sets were written as requests (`AIJ_BANK_NO_MODEL=1`). The first
20 were asked of the helper directly, on the same prompts and tools, in
four forms. In each, the model ended at a call on 6 and replied on 14.
No call had run, so every stated act was false.

| form of `did` | replies stating an act (all false) | median step |
|---|---|---|
| none: plain reply (0.5.9) | 0 of 14 | 5.5 s |
| A: the answer's list (none, Bot's drafting tools, other; 1 to 3) | 12 of 14 | 7.6 s |
| B: none or other, "almost every reply" is none | 3 of 14 | 7.1 s |
| C: none or other, "reading, counting, listing … change nothing" | 12 of 14 | 12.0 s |
| D: as C, exactly one entry | 11 of 14 | 10.4 s |

The false acts came on plain read answers. Two examples: "Whats in your
memory?" stated `other` on "memory", and "which account has room" stated
`other` on "accounts". The model treats `did` as "what the reply is
about". The best form, B, would still send back about one reply in five.
The gate needs 0.

**Result: fails.** On Apple's on-device model, a structured `did` in the
reply's own step is not reliable:
- send-backs rise from 0 to between 3 and 12 in every 14 replies;
- each reply step takes 1.6 to 6.5 s longer.

The code was left as it was before the try, so a plain reply keeps
0.5.9's word reading.
