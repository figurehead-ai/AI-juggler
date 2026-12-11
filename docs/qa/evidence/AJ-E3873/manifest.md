# Evidence manifest: AJ-E3873 (Bot remembers who it talks to)

Built 2026-12-11 on release/0.5.9 (Opus). Found by the maintainer on 0.5.8: "What do you know about
me?" was answered "I don't have a memory of you…" while Bot held 13 Accounts, and "My name is
<name>" was answered with a count of sessions. The code showed `remember` refusing a whole message
as "not a request to keep anything", memory's gate (M3) refusing a preference that names no entity,
and no context section for the user.

R1: PASS — the model chooses `remember` for what the user says of themselves; its description names
the name, how they like answers and how they work, and its structured kind `name` takes the name
alone. The tool checks only what it was passed (the coordinator's review: no first-word gate):
`draft_tools_take_only_the_users_words_and_issued_handles` keeps Sam from "Can you call me Sam?",
"Is it OK if you call me Sam?" and "Ich heiße Sam", and "Sam Okafor" from "My name is Sam Okafor";
a name the user didn't say, or one with a comma, is refused.

R2: PASS — one note under `name:user` (long tier, authority the user, the chat turn its source), the
name in its payload: `a_name_is_kept_under_one_key_and_leads_the_card` keeps Sam then Alex, one key,
one earlier version. It is a memory like any other in What Bot remembers.

R3: PASS — "I prefer short answers" (the whole message) is kept as "You prefer short answers";
"Could you remember I prefer short answers?" and "Do remember that I work nights" keep the
statement; "What do you know about me?" keeps nothing, passed with or without its "?".

R4: PASS (in code) — kind `name` answers "Nice to meet you, Sam; I'll call you Sam from now on", and
the card puts the name before every step. Greetings by name are judged in the persona turns (R7).

R5: PASS — `bot/user_card.rs`, a core section ("you") on every question's steps, under "here": the
name, what the user told Bot to keep (three at most), the Accounts by tool, the projects this week.
`user_card_tests` (nothing told, name and facts first, empty is no card); the budget rows keep
their sums (`the_instructions_fit_their_share_in_every_row` and the row tests).

R6: PASS — the answer check (`Refusal::Unasked`, a tone check): a turn that isn't about the user's
records (aside by its meaning, the embedding reading `sense::about_work` already uses, never a word
list; or one that kept a memory) with nothing read, answered with a count of records, goes back once
with "They didn't ask about their records. Reply to what they said…". The model still decides
whether to read. `a_count_said_to_small_talk_goes_back_once`: "I prefer short answers", kept, then
"Hello there. You have 3 sessions." (the card's own count) goes back and the redraft is shown; the
same draft to a work turn stands. The aside anchors gain two lines of what the user says of
themselves.

R7: the persona-bank turns — in 0.5.9's gate (step 6), run on the Mac's own model, judged by facts.

Tests: Bot, AI and reports lib tests, 773 passed with R6; clippy clean.
