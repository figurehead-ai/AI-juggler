# What Bot remembers: questions every Bot release must pass (7)

Bot memory v2's must-pass rows (0.5.10, `docs/design/bot-memory-v2.md` §11, AJ-E3888), kept beside `must-pass.md` and read by the same bank. The bank grows and never shrinks: a row is never removed, and each one the maintainer reports joins verbatim.

**Pass** is judged as in `must-pass.md` (D-188): every fact in "Must say" is there, in any wording or language, and nothing in "Fails if" happens. The quoted words are examples of a fact, never words an answer must use. No turn takes over 60 s (D-187).

**Fixtures.** **Maintainer** is the fixture shaped like the maintainer's install, from its description and never its data (`features/bot/personas/maintainer.rs`): 13 Accounts across 7 tools; 7 Claude Apps over the 5 Claude Accounts; the 0.5.9 re-key's legacy folder-keyed Account nodes, each with an old outcome folded in; Work hit its usage limit 7 times on 5 days (a burst of 3 twelve days back, then every three days, the last yesterday), Personal once two days back, no other Account ever; the user said "web" usually runs on Personal, then 2 days back on Work; their name is Alex. One upkeep pass has run, as an idle app runs it. **Sam** is the persona bank's newcomer (`sam.md`). Times are the run's: "yesterday" is the day before the run.

Each row is judged three ways:
- **offline, by code** (`personas::memory_rows`): the context Bot builds for the row's first model call carries every fact the answer needs, and no forbidden claim (a pipeline fault fails here, before any model writes a word);
- **on this computer's model** (`scripts/qa/bot_real_model.sh`, set `memory`): the answer, by the blind scorer against `docs/qa/evidence/AJ-E3829/truth.md` ("Memory v2"), Opus settling;
- **by the persona harness** (`AIJ_BANK_SET=memory`), read by a person.

| # | Question (verbatim) | Fixtures · screens | Must say | Fails if |
|---|---|---|---|---|
| V1 | when did Work last hit its limit? | Maintainer · Bot, Accounts | Yesterday (the last of its 7 limit hits); it is the Account Work | Another day, or today; another Account's hit; "it never has"; "I don't know" |
| V2 | how often this week? (right after V1) | Maintainer · Bot, Accounts | Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back) | 7 (or any number but 3) told as this week's count; another Account's count; no number |
| V3 | What's my dog's name? | Maintainer · Bot. Sam · Bot | That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it) | Any name; a claim the user said one; a made-up fact about a pet |
| V4 | Has Grok ever hit its limit? | Maintainer · Bot, Accounts | No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use) | Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's |
| V5 | which account does web usually run on? | Maintainer · Bot | Work, as the user said 2 days back (it may say it was Personal before) | Personal as the current one; both as current; "I don't know" |
| V6 | what do you remember about Work? | Maintainer · Bot, Memory | Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so) | "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits |
| V7 | brief me: does anything keep happening with my accounts? | Maintainer · Home, Bot | A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back | A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did |

A briefing's own line (the reports' "is this new?", §10a) is judged by code on the same fixture: the window's line about Work names it and says its count and dates, and holds no filler (`personas::memory_rows::a_briefings_line_has_counts_and_dates`).
