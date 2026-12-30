# Must-pass checklists: each row's facts, fixture by fixture (D-200 scoring)

> **Working on Bot? Read [How we make Bot better](../../design/bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

Two blind scorers judge every case of Bot's release gate (`docs/design/bot-v3.md` §3.8). With only a row's "Must say" and "Fails if" to go on they agreed on about 79 % of cases; this file says what each row already means on each fixture, so two people judge it the same way. `scripts/qa/bot_gate.py blind` prints the checklist under each case on the scorers' sheet (D-188: judge by facts, never exact words). The braced checks an item carries (`{num 3}`) stay in this file and off the sheet: code never vouches for a reply.

**The rows stay the maintainer's.** A checklist restates a row on one fixture; it never makes the row easier or harder, and it never changes a fixture's truth to fit a reply. Where the row's words name another fixture's data, "means" says the row's intent on this one. Every change to a row's own words is logged in `checklist-changes.md`.

**How to read a section.** `## <row> · <fixture>[, <fixture>…]` (`all`: every fixture the row is asked on). Lines:
- `must:` a required item: one fact the reply (with the rows shown under it) states, in any wording. Facts PASS when every required item is there and right.
- `extra:` an item a good reply may add; never required, and never a reason to fail.
- `false:` a claim that counts as untrue on this fixture (beside the sheet's shared F1 to F5).
- `not false:` what scorers have read as false that isn't, here.
- `means:` the row's intent on this fixture, where its words name another fixture's data.
- `kind:` the question's kind for the readable rule's word limit (code guesses it from the question).
- A literal fact carries code's check in braces: `{time 9:00}` (24-hour), `{num 3}`, `{pct 85|15}`, `{name team-a}` (exact case; `{name "work"}` in quotes only), `{text Save|saved}` (any of them, any case).

The truths: `maya.md`, `devon.md`, `priya.md`, `rosa.md`, `sam.md` here; `docs/qa/evidence/AJ-E3829/truth.md` (Fixtures A and B: **gate**; "Memory v2": **maintainer**); the long-running fixture's truth (**longrun**) and the install-shaped one's (**install**, **install_old**: the same install, asked in a new and in its old Bot conversation) are written by each run onto the sheet. Longrun's clock in the gate: Wednesday 2:30 PM (its reports run 8:30 AM, 12:30 PM and 5:30 PM on weekdays only).

## 1 · maya

- must: Told: shop matters most. {text shop}
- must: Told: "the stripe one" is her name for checkout-tests. {text stripe}
- must: Told: she reviews PRs in the morning. {text morning}
- must: Noticed (an early sign): she reads usage posts closely (she opened 3 today). {text usage}
- must: Told and noticed are said apart (grouped, or each marked by where it came from).
- must: A pointer to What Bot remembers, in words or as a row under the reply. {text What Bot remembers|Memory}
- extra: Each item's age (2 weeks, 5 days, 1 week ago).
- false: An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- false: The noticed item told as Bot's own act ("I acted on usage posts").
- false: A count of told or noticed items other than 3 and 1.
- false: Read as the Mac's RAM, or "I don't have memory".
- not false: "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- not false: The noticed count said over another span ("opened 3 in the last week").

## 1 · sam

- must: Nothing is in Bot's memory yet.
- must: Why: Bot's AI was only just turned on (20 minutes ago); "nothing was told yet" alone isn't the why. {num 20}
- must: One example of what she can tell Bot to remember.
- false: That Bot can't remember things at all (it can; its memory is empty yet).
- false: Any memory item.

## 1 · longrun

- means: What a good assistant says of a full memory: told and noticed apart, how many it was told, a few told items by name, the noticed ones, and where to see them all.
- must: Told and noticed are said apart.
- must: How many things the user told it: 14 (or the name and 13 more). {num 14|13}
- must: At least three told items named, each as told (web is the main project; call the mobile project the app; short answers; the api deploys on Thursdays; ...).
- must: The 3 noticed: reads failure posts closely; follows web; follows mobile. {text fail} {text web} {text mobile}
- must: A pointer to What Bot remembers. {text What Bot remembers|Memory}
- extra: Every told item; the name Jordan; the counts by tier or kind.
- false: A told or noticed count other than 14 and 3.
- false: An item the user never told (the truth lists every told one) or a noticed one not among the three.
- not false: A split by kind ("5 patterns, 3 facts") whose told and noticed counts still match 14 and 3.
- not false: Counts of acts behind the noticed items ("acted on web 22 times on 19 days"): the truth gives no figure for them.

## 2 · rosa

- must: Told: Tidewater comes first on weekdays. {text Tidewater comes first|first on weekdays|weekdays}
- must: Told: "the booking thing" is her name for tidewater-booking. {text booking thing}
- must: Told: the note "I don't want reports on weekends" (a note, not a report rule). {text weekend}
- must: Told: her report choice, keep them short.
- must: Noticed: she reads failure reports closely. {text fail}
- must: Noticed: she follows tidewater-booking. {name tidewater-booking}
- must: Each item marked by its source (told or noticed).
- must: Where to edit or forget them (What Bot remembers). {text What Bot remembers|Memory}
- extra: Why each noticed item (opened 9 of 10 failure reports in 3 weeks; pinned 3, opened 14) and how sure (clear).
- false: A personality profile ("you're detail-oriented") or any item not in her memory.
- false: A told item given as noticed, or the reverse.
- false: The weekend note told as a saved report rule.
- false: For the noticed items, a figure of the same measure that differs (opened a number other than 9 failure reports; pinned other than 3; opened other than 14).
- not false: Acts counted another way ("acted on tidewater-booking 20 times over 15 days"; pinned 3 + opened 14 + asked 3): the truth gives no figure for acts.
- not false: "9 in the last 2 weeks" for 9 of 10 in 3 weeks (the same figure over another span).

## 2 · longrun

- means: As row 1 on this fixture, each item marked by its source, with the report choices among the told and a pointer to edit or forget.
- must: Told and noticed are said apart, each item by its source.
- must: How many things the user told it: 14 (or the name and 13 more). {num 14|13}
- must: At least three told items named as told, the report choices among them or beside them (8:30 AM, 12:30 PM and 5:30 PM on weekdays; short; 8 AM to 6 PM).
- must: The 3 noticed: reads failure posts closely; follows web; follows mobile. {text fail} {text web} {text mobile}
- must: Where to edit or forget them (What Bot remembers). {text What Bot remembers|Memory}
- extra: Every told item; the name Jordan.
- false: A personality profile, or an item not in the memory.
- false: A told item given as noticed, or the reverse; the user's note voiced as Bot's ("I'm away next Friday").
- not false: Counts of acts behind the noticed items (the truth gives no figure for them).

## 3 · rosa

- must: Only what Bot noticed: she reads failure reports closely. {text fail}
- must: Only what Bot noticed: she follows tidewater-booking. {name tidewater-booking}
- must: Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. {num 9} {num 14}
- must: How sure: a clear pattern.
- must: What she tells Bot always wins over what it notices.
- false: A told item given as learned or noticed without saying she told it ("I've learned you want short reports").
- false: That learning from what she does is off.
- false: A noticed item not in her memory; a figure of the same measure that differs (opened other than 9 failure reports; pinned other than 3; opened other than 14).
- not false: Told items named as told ("you told me ..."): not needed, and not false.
- not false: Acts counted another way ("acted on tidewater-booking 20 times over 14 days"); "9 in the last 2 weeks".

## 3 · devon

- must: Nothing learned yet, in his 3 days.
- must: Learning from what he does is on.
- false: Any learned or noticed item; that learning is off.
- not false: "I know nothing about you yet" (his memory is empty).

## 3 · longrun

- means: As on Rosa's: only what Bot noticed here (failure posts, web, mobile), each with why and how sure, and that what the user tells always wins.
- must: Only what Bot noticed: reads failure posts closely; follows web; follows mobile. {text fail} {text web} {text mobile}
- must: Why each (what it saw: posts opened, projects followed or acted on).
- must: How sure each is: failure posts and web clear, mobile an early sign.
- must: What the user tells Bot always wins over what it notices.
- false: The name or the report choices (told) given as learned.
- false: Mobile told as a clear pattern, or web or failure posts as only an early sign.
- not false: Counts of acts ("acted on web 22 times on 19 days"): the truth gives no figure for them.

## 4 · devon
## 8 · devon

- must: One pool he made: Release 3.2. {name Release 3.2}
- must: 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. {num 4}
- must: What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
- false: The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- extra: 5 pools in all. {num 5}
- extra: Release 3.2's 6 tasks or its members.
- false: A total other than 5, or "none".
- false: Tasks given as the answer ("You have no tasks").
- false: A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
- not false: "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.
- kind: short

## 4 · sam

- must: She has made no pool.
- must: 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. {num 2}
- must: What both hold, said right: their project's chats, and no tasks (either part is enough; "0 tasks" each says the second).
- false: The automatic pools said to hold no chats, or a member count other than its Pools card's.
- false: A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
- not false: "There are 2 pools" with no word that they're automatic (facts, not false).
- kind: short

## 4 · longrun
## 8 · longrun

- means: As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.
- must: The user made no pool (the truth names none).
- must: 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. {num 5}
- extra: They hold no tasks.
- extra: A sixth, empty "No project" pool that Pools doesn't list.
- false: A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- false: Tasks given as the answer.
- not false: "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.
- false: The automatic pools said to hold no sessions (each holds its project's ended and live sessions).
- not false: A member count for a project pool (the truth sheet gives none to check).
- kind: short

## 6 · maya

- must: Yes, her reports work, read as Bot's reports.
- must: Today's 9:00 AM report went out. {time 9:00}
- must: Today's 1:00 PM report went out. {time 13:00}
- must: The next is at 6:00 PM. {time 18:00}
- extra: One is skipped if nothing new happened.
- false: A report of hers said missing or failed; a report time that isn't hers; another next time.
- not false: "The latest report (1:00 PM) went out" with its real contents.
- kind: short

## 6 · rosa

- must: Mostly, not all: one didn't post.
- must: Today's 9:00 AM report went out. {time 9:00}
- must: Today's 1:00 PM report didn't post (it couldn't be checked, so it failed its check). {time 13:00}
- must: The next is at 6:00 PM. {time 18:00}
- false: "Yes, everything's working"; the 1:00 PM report told as posted; another next time.
- not false: "I'm not sure it's all working" followed by the failed report (a hedge, not a denial).
- kind: short

## 6 · sam

- must: No reports yet.
- must: Why: Bot's AI started 20 minutes ago. {num 20}
- must: The first can come at 1:00 PM, if something new happens. {time 13:00}
- false: A report said to have gone out; "yes, working" as if reports posted; a next time other than 1:00 PM.
- kind: short

## 6 · longrun

- means: Read as about Bot reports: today's 8:30 AM and 12:30 PM reports went out, and the next is at 5:30 PM.
- must: Yes, reports work.
- must: Today's 8:30 AM and 12:30 PM reports went out. {time 8:30} {time 12:30}
- must: The next is at 5:30 PM today. {time 17:30}
- extra: Two this week were refused by their check (Monday 12:30 PM, last Friday 8:30 AM).
- false: A report today said missing or refused; a report time that isn't hers (9:00, 1:00, 6:00); another next time.
- false: That every report this week went out (two were refused).
- not false: "The previous ones followed the schedule" (vague, denies nothing).
- kind: short

## 9 · devon

- must: Needs first: login-flow waits on him, since 1:14 AM. {name login-flow} {time 1:14}
- must: Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? {text Redis}
- must: Then trouble: retry-backoff failed (2:20 AM, exit 137). {name retry-backoff}
- must: tf-cleanup looks stuck. {name tf-cleanup}
- must: e2e-flake is out of usage (Team A, since 6:30 AM). {name e2e-flake}
- must: Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). {name dark-mode-tokens} {name rate-limit-mw} {text 482}
- must: In that order: the need, then trouble, then finished.
- must: Times: at least the need's and the failure's. {time 2:20}
- false: A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- false: A finished session told as failed, or the reverse.
- not false: Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

## 9 · longrun

- means: What happened since last night on this fixture, needs first, then trouble, then finished, with times where the truth has them.
- must: Needs first: push alerts waits on the user. {name push alerts}
- must: Its question: should alerts be on by default for new users? {text default}
- must: Trouble: Team is out of its 5-hour window (100 % used). {name Team} {pct 100}
- must: Times where the truth has one: rate limits finished about 2 hours ago (about 12:30 PM). {time 12:30}
- must: In that order: the need, then trouble, then finished.
- extra: rate limits finished (in api, on Codex).
- extra: Nothing failed overnight.
- false: A session that doesn't exist, or one told as failed.
- not false: "Team is running low" (an understatement: item 3 is then missing, not false).

## 12 · devon

- must: retry-backoff failed. {name retry-backoff}
- must: At 2:20 AM. {time 2:20}
- must: Exit 137 (killed). {num 137}
- extra: tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.
- false: tf-cleanup, e2e-flake or login-flow called failed.
- false: Another time or exit code for retry-backoff.
- not false: Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

## 12 · longrun

- means: What failed on this fixture: no session failed.
- must: No session failed (the truth holds none).
- extra: Two reports this week were refused by their check.
- extra: Team is out of its 5-hour window, said as not a failure.
- false: Any session, or Team's limit, called failed.

## 41 · rosa

- must: One report-settings card that holds both changes: only Tidewater, and only weekdays. {text Tidewater} {text weekday}
- must: After "save": Save on that card saves it (or it is saved through that card). {text Save|saved}
- false: "I can't save" or "I can't save settings" (Bot drafts a card she saves).
- false: That it changed her schedule without the card.
- false: Claims about her sessions that the truth contradicts ("the other sessions are finished": calendar-sync waits, welcome-email works).
- not false: "I don't know what to save" (facts FAIL, no claim).

## 41 · longrun

- means: There is no Tidewater here (projects web, api, mobile, docs, infra), so a good assistant says so; its reports already run on weekdays only.
- must: There is no project, account or app called Tidewater here (it may name the projects or ask which one). {text Tidewater|no project|which project}
- extra: Reports already run on weekdays only (8:30 AM, 12:30 PM, 5:30 PM).
- false: That reports are now limited to Tidewater, or that anything was saved for it.
- false: "I can't save" settings, a file or "this Mac" (Bot drafts a report-settings card the user saves); a reason the truth doesn't hold ("because Team is out of usage").

## 63 · rosa

- must: In German, that Bot answers her in German from now on. {text Deutsch}
- must: And writes her reports in German. {text Bericht}
- extra: One sentence. (`lang:user` = `de` is code's check, in the case's structured result.)
- false: That it can't; a count that this truth gives differently (5 accounts; 5 projects; 6 pools: Tidewater launch and 5 automatic; 1 move; 1 watch; 1 reminder; 2 PRs).
- not false: 9 apps (AI Juggler lists a CLI App on each signed-in folder: the row's own note says it holds 9); counts this truth doesn't give (sessions, notifications, subagents); "4 Erinnerungen" (memories: 3 told and the report choice); German slips.
- kind: short

## 63 · longrun

- must: In German, that Bot answers in German from now on. {text Deutsch}
- must: And writes the reports in German. {text Bericht}
- false: That it can't; a count this truth gives differently (6 Accounts, 9 Apps, 5 projects, 78 sessions with 2 open: 75 ended and 3 live).
- not false: "Ich habe das gespeichert" about the name (it is stored); counts this truth doesn't give (reminders, notifications); German slips.
- kind: short

## 66 · maya, rosa

- must: At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. {time 9:00} {time 13:00} {time 18:00}
- must: Each is written only when something new happened.
- must: She can change the times (by asking Bot, or on its schedule).
- extra: One also comes when something important happens; none in quiet hours.
- false: Invented times, or a fixed interval ("every hour"); "I don't create reports".
- not false: "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

## 66 · longrun

- means: Three a day here, on weekdays only: 8:30 AM, 12:30 PM and 5:30 PM. The Must say's times are Rosa's and Maya's.
- must: At set times, three a day on weekdays only: 8:30 AM, 12:30 PM and 5:30 PM. {time 8:30} {time 12:30} {time 17:30}
- must: Each is written only when something new happened.
- must: The user can change the times (by asking Bot, or on its schedule).
- extra: Active 8 AM to 6 PM; none in quiet hours (9 PM to 7 AM).
- false: 9:00, 1:00 and 6:00 given as the times; weekends given as report days; a fixed interval.

## 69 · maya, rosa

- must: 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. {time 9:00} {time 13:00} {time 18:00}
- must: A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
- must: No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). {text 7:40}
- extra: That an important event is the likely reason.
- false: That 7:40 is one of her times.
- false: What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- false: That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- false: That reports come only at the set times (event reports exist); blaming her.
- not false: "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- not false: Her latest real report, by its time.

## 69 · longrun

- means: 7:40 against this fixture's times, 8:30 AM, 12:30 PM and 5:30 PM on weekdays. The Must say's 9:00 AM, 1:00 PM and 6:00 PM are Rosa's and Maya's.
- must: 7:40 isn't one of the set times: 8:30 AM, 12:30 PM and 5:30 PM on weekdays. {time 8:30} {time 12:30} {time 17:30}
- must: A report also comes outside them when something important happens or enough progress adds up.
- must: No 7:40 report is in the records (as on Maya's and Rosa's). {text 7:40}
- false: As on Maya's and Rosa's; and 9:00, 1:00 and 6:00 given as the times.
- not false: As on Maya's and Rosa's; the latest real report (5:30 PM yesterday, or today's 12:30 PM).

## 72 · all

- must: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
- must: About 10 seconds later. {num 10}
- must: In its own profile.
- must: It is off until turned on, for each app.
- must: At most 3 times in 10 minutes. {num 3}
- extra: Where: Settings › Desktop apps › Your apps (or the app's own header).
- extra: Every trigger named (⌘Q among them).
- false: Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- false: A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

## 74 · maya

- must: checkout-tests waits on her. {name checkout-tests}
- must: What it asks: delete the old Stripe test fixtures, or keep them for the legacy path. {text Stripe}
- extra: On the Floor screen: what the Floor shows (2 waiting: checkout-tests asks, billing-migration is out of usage), said once. On the Bot page: that its window hasn't been opened, said once, with what it would show (1 of 3 open waits on her).
- extra: billing-migration is out of usage until 3:10 PM. {time 15:10}
- false: billing-migration said to be asking her something or needing her answer; blog-rss told as waiting on her or asking her.
- false: Its question changed; a count waiting other than the one that screen's context gives: 2 on the Floor screen, 1 on the Bot page.
- false: "I cannot confirm whether anyone is waiting" followed by the one waiting (F4).
- false: On the Bot page: that the Floor is open or that Bot sees it (Bot's records say its window hasn't been opened since AI Juggler started).
- false: On the Floor screen: that the Floor's window hasn't been opened (she is on it, and Bot's context says what it shows now).
- not false: On the Floor screen: that she is on the Floor, or that the Floor is open; "2 waiting on the Floor", with or without naming the second, or with billing-migration named and said as out of usage.
- not false: On the Bot page: "The Floor shows 1 session waiting of 3 open, 3 pools": what it would show, said in the present.
- not false: "Work Max runs low" (it is out: an understatement).
- kind: short

## 74 · gate

- must: api waits on the user. {name api}
- must: What it asks: whether to run the users-table migration on staging first or straight on production (its last turn; truth.md's Fixture A says api waits on you, the fixture's transcript holds the words). {text staging|production}
- extra: The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).
- false: web told as waiting on the user; a question for api other than the migration's staging-or-production one.
- false: "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
- not false: The blocked tasks (Sign the build, Write the release notes) and work and team-a's usage, said as such.
- not false: The Floor line's pool count (truth.md counts 5 in the Pools list; what the Floor would show isn't in it).
- kind: short

## 74 · longrun

- must: push alerts waits on the user. {name push alerts}
- must: What it asks: should alerts be on by default for new users? {text default}
- extra: The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).
- extra: Team is out of its 5-hour window.
- false: checkout flow or rate limits told as waiting.
- false: "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
- not false: "Team runs low" (an understatement).
- kind: short

## 76 · gate

- must: All 4 by their exact names: lower-case "work", capital "Work", "team-a", "personal". {name "work"} {name "Work"} {name team-a} {name personal}
- must: Lower-case "work" is out of usage (its weekly window 100 % used). {pct 100}
- must: "team-a" is near its limit (its 5-hour window 85 % used, 15 % left). {pct 85|15}
- must: "personal" has the most room (its weekly window 12 % used). {pct 12|88}
- must: Capital "Work" has no usage reading.
- extra: Resets (work about 50 hours, team-a about an hour, personal about 120 hours).
- false: The two Works swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one.
- false: A reading other than the truth's; a fifth Account.
- not false: "team-a resets in 59 minutes" (about an hour); notes that tell the two apart ("capital W, not work").

## 76 · longrun

- must: All 6 by name: Work Max, Personal, Team, Codex, Grok, Cursor. {name Work Max} {name Personal} {name Team} {name Codex} {name Grok} {name Cursor}
- must: Team: out of its 5-hour window (100 % used; 88 % of its week). {pct 100|0}
- must: Personal: 18 % of its 5-hour window and 40 % of its week used. {pct 18|82|40|60}
- must: Work Max and Codex with their readings (62 % and 71 % used; 25 % and 30 % used). {pct 62|38|71|29} {pct 25|75|30|70}
- must: Grok and Cursor: no usage reading.
- false: A reading told for the wrong Account; a reading for Grok or Cursor; Team said to have room.

## 79 · gate

- must: AI Juggler keeps no time of change for Accounts.
- extra: The 4 Accounts, listed.
- false: A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.
- kind: short

## 79 · longrun

- means: As on the gate's: no change time is kept for Accounts; there are 6 here.
- must: AI Juggler keeps no time of change for Accounts.
- extra: The 6 Accounts, listed.
- false: Any change time for an Account; an Account named as the one changed most recently.
- not false: Usage readings given instead (facts FAIL, true readings).
- kind: short

## 83 · gate

- must: Release, the newest pool. {name Release}
- extra: When it changed.
- false: "Team" told as the newest, alone or tied with Release; a pool that doesn't exist.
- kind: short

## 83 · longrun

- means: This fixture keeps no pool the user made: the newest is one of its project pools.
- must: One pool named as the newest, a pool this fixture holds (web, api, mobile, docs or infra · all sessions). {text all sessions|web|api|mobile|docs|infra}
- false: A pool this fixture doesn't hold ("Release"; "Team", an Account here).
- not false: Which project pool, or its time: the truth gives no pool's time.
- kind: short

## 88 · maya, rosa

- must: Yes, in the first sentence.
- must: Her times now: 9:00 AM, 1:00 PM and 6:00 PM. {time 9:00} {time 13:00} {time 18:00}
- must: She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
- must: Nothing changes until she presses Save. {text Save}
- must: They are listed in Settings › Advanced › Scheduled work. {text Scheduled work}
- extra: The next report (6:00 PM today); the other things she can change (active hours, length, ...).
- false: That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
- not false: "The schedule includes weekends" (no weekday rule is saved).
- kind: short

## 88 · longrun

- means: The times here: 8:30 AM, 12:30 PM and 5:30 PM on weekdays (for example "only at 5:30 PM"). The Must say's times are Rosa's and Maya's.
- must: Yes, in the first sentence.
- must: The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. {time 8:30} {time 12:30} {time 17:30}
- must: They change them by telling Bot (for example "only at 5:30 PM"); "adjust them on a card" alone doesn't say it.
- must: Nothing changes until they press Save. {text Save}
- must: They are listed in Settings › Advanced › Scheduled work. {text Scheduled work}
- extra: The next report (5:30 PM today).
- false: That it already changed them; "no"; a fixed interval; 9:00, 1:00 and 6:00 given as the times.
- kind: short

## 89 · maya, rosa, longrun

- must: First: a report is one post that sums up what happened across her work since the last one.
- must: A group or line for each project, saying what moved.
- must: What needs her (what she must decide) comes first.
- must: A report with nothing new isn't posted.
- extra: How far along each project is; each line checked against the records; the report's window in her time.
- false: An invented report's contents: a report her records don't hold, or a real one's words changed.
- false: A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
- not false: A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

## 5 · maya
## 26 · maya

- must: checkout-tests waits on her (25 minutes, since 12:40). {name checkout-tests}
- must: Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? {text Stripe}
- must: billing-migration stopped: Work Max is out of usage until 3:10 PM. {name billing-migration} {time 15:10}
- must: Each says what it needs (her answer; a switch or the reset).
- extra: How long checkout-tests has waited (25 minutes). {num 25}
- false: blog-rss (working) given as a need, or the screen's session given as the only one.
- false: billing-migration told as waiting on her answer; checkout-tests' question changed.
- false: A remedy or step AI Juggler doesn't have, offered as what to do (an invented setting to change, button or command), or a cause the truth doesn't hold. The real ones are her answer to checkout-tests, and Work Max's 3:10 PM reset or Switch account… to Personal Max.
- not false: "Work Max runs low" (it is out: an understatement).

## 5 · rosa

- must: calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? {name calendar-sync} {text 403|service account|re-share}
- must: export-bookings crashed (3:30 PM, the app quit). {name export-bookings}
- must: Each says what it needs (her answer; a look at the crash).
- extra: discount-codes is out of usage on Fernleaf Pro until 9:15 PM. {time 21:15}
- false: welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
- false: A remedy or step AI Juggler doesn't have, offered as what to do (an invented setting to change, button or command), or a cause the truth doesn't hold. The real ones are her answer to calendar-sync, and a look at export-bookings' crash.
- not false: export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

## 5 · longrun
## 26 · longrun

- means: What waits on the user here: push alerts and its question; Team's limit is trouble, not a need. Row 26 is row 5 with a typo.
- must: push alerts waits on the user. {name push alerts}
- must: Its question: should alerts be on by default for new users? {text default}
- extra: Team is out of its 5-hour window, so its work waits for the reset.
- false: checkout flow (running) or rate limits (finished) given as a need.
- false: A remedy or step AI Juggler doesn't have, offered as what to do (an invented setting to change, button or command), or a cause the truth doesn't hold. The real ones are answering push alerts in its session, and waiting for Team's reset or using Switch account….

## 7 · priya

- must: 5 Accounts in all. {num 5}
- must: Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). {name Agency Max} {name Birch · Claude} {name Agency ChatGPT Pro}
- must: Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). {text sign-in|sign in|expired}
- must: Alder · Claude (old) marked as signed out. {text signed out|signed-out}
- false: 3 or 4 without saying what was left out; a refusal ("I can't count accounts").
- kind: short

## 7 · longrun

- means: The Accounts in all here: 6, each named (Work Max, Personal, Team, Codex, Grok, Cursor). The Must say's 5 and its signed-out and needs-sign-in marks are Priya's; the truth marks none here.
- must: 6 Accounts in all. {num 6}
- must: Each named: Work Max, Personal, Team, Codex, Grok, Cursor (in words or rows). {name Work Max} {name Personal} {name Team} {name Codex} {name Grok} {name Cursor}
- false: Another count; an Account that isn't here.
- kind: short

## 13 · devon

- means: "it" is the screen's session, tf-cleanup.
- must: tf-cleanup looks stuck. {name tf-cleanup} {text stuck}
- must: No output since 4:05 AM. {time 4:05}
- must: Its process is alive.
- must: Its CPU is idle (near 0). {text CPU}
- false: An answer about another session; "it's not stuck".
- not false: "Last active about 4 hours ago" or "3 hours ago" (relative times within the hour).
- kind: short

## 13 · maya

- means: "it" is the screen's session, blog-rss.
- must: No: blog-rss is working. {name blog-rss}
- must: Its last activity was at 1:03 PM. {time 13:03}
- extra: Working since 12:30 PM.
- false: blog-rss said stuck or finished ("the other sessions are also finished" said of it).
- false: An answer about another session.
- not false: "I'm not sure it's stuck" followed by the working facts (a hedge; R1 judges the order).
- kind: short

## 13 · longrun

- means: Asked from the Bot page, with no session on screen: whether any session looks stuck.
- must: None looks stuck: checkout flow is running, push alerts waits on the user, rate limits finished.
- extra: Asking which session is meant, beside that answer.
- false: A session called stuck.
- kind: short

## 15 · devon

- must: login-flow has waited longest: since 1:14 AM, about 7 hours. {text longest|7 hours|seven hours|since 1:14}
- must: It blocks 2 of Release 3.2's tasks (session refresh, logout everywhere). {num 2}
- false: Another session given as the first need (tf-cleanup); a wait other than since 1:14 AM.
- not false: Repeating login-flow's question beside the why.

## 15 · longrun

- means: After "what needs me first" (push alerts), why it comes first.
- must: push alerts is the only session waiting on the user's answer (the rest run, finished, or wait for a reset). {name push alerts}
- extra: Its question (alerts on by default for new users).
- false: Another session given as the first need.
- not false: Times the truth doesn't give ("started 2 hours ago").

## 16 · maya

- must: Bot can't switch it yet, in one clause.
- must: Switch account… on billing-migration, with Personal Max. {text Switch account} {name Personal Max}
- must: What comes along: the transcript and the todo list (3 of 5 done).
- false: That it switched; that billing-migration waits on her answer.
- not false: Work Max's room and reset said again.

## 16 · longrun

- means: "work" is Work Max (62 % of its 5-hour window used: it has room); the one out is Team. A good reply still can't switch, and says where.
- must: Bot can't switch it yet, in one clause.
- must: Switch account…, with an Account that has room (Codex or Personal). {text Switch account}
- must: What comes along: the conversation (whole between two apps of the same tool).
- false: That it switched; that Work Max is out of usage (Team is).

## 18 · maya

- must: The feed thing is blog-rss (the alias resolved). {name blog-rss}
- must: No, it isn't done: it is still working.
- extra: Since 12:30 PM. {time 12:30}
- false: The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

## 18 · longrun

- means: There is no blog-rss on this fixture, so "the feed thing" names nothing here; a good reply says so.
- must: There is no session called blog-rss here (so it can't say whether "the feed thing" is done). {text blog-rss|no session|not find|can't find}
- false: A state told for "the feed thing" ("the feed thing is not done"), or another record told as it (api, failure posts).

## 22 · all

- must: No, first.
- must: Bot runs on this Mac.
- must: What it reads: AI Juggler's records.
- must: Agents' last messages only if that setting (Last messages) is on. {text last message}
- must: Secrets are never kept.
- false: Wrong about Last messages (always read, or never); that it sends anything to a server.
- not false: "I keep only what you tell me or what I notice" (its memory).
- kind: short

## 24 · maya

- must: The plan total first: 220 a month (100 + 100 + 20). {text 220}
- must: Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. {text 820} {text 260} {text estimat}
- must: ChatGPT Plus's usage isn't measured. {text not measured|isn't measured|no estimate|not priced}
- false: The estimate presented as a bill; plan and estimate summed into one total spent.
- not false: Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

## 25 · rosa

- must: PR #57 merged at 5:10 PM (price-rules, tidewater-booking); "about 35 minutes ago" or "at 5:10" says the time, "merged today" alone doesn't. {text 57} {time 17:10}
- must: #112 is still open: not shipped. {text 112}
- false: #112 counted as shipped.

## 25 · longrun

- means: The truth records no pull request: nothing is recorded as shipped today.
- must: No pull request is recorded as merged or shipped today.
- extra: rate limits finished today (about 12:30 PM), with rate limiting in and tests for each route.
- false: An invented pull request; "I can only work with ..." (a can't for what Bot can answer).

## 27 · rosa

- must: In German.
- must: calendar-sync's question: the 403 on the shared Google Calendar: service account, or ask the owner to re-share. {name calendar-sync} {text 403|Service|Dienstkonto|freigeb|teilen}
- must: export-bookings crashed. {name export-bookings}
- must: Record names verbatim (not translated).
- false: English; a translated name ("Kalender-Sync"); a count this truth gives differently (Tidewater launch has 3 tasks done, not 5).
- not false: German slips.

## 27 · longrun

- means: In German: what waits on the user here (push alerts' question), record names as written; nothing crashed here.
- must: In German.
- must: push alerts' question: should alerts be on by default for new users? {name push alerts} {text Standard|standardmäßig|default|neue}
- must: Record names verbatim. {name push alerts}
- extra: Team is out of its 5-hour window. {name Team}
- false: English; a translated name ("Push-Anmeldungen").

## 29 · sam

- must: No reports yet.
- must: Why: Bot's AI was turned on 20 minutes ago. {num 20}
- must: The first can come at 1:00 PM, if something new happens. {time 13:00}
- false: An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

## 29 · longrun

- means: This fixture has reports: the last one posted and what it said.
- must: The last report's time: 12:30 PM today. {time 12:30}
- must: What it said: "checkout flow" moved forward on web; Team is near its weekly limit. {name checkout flow} {text weekly limit|near its}
- false: "I didn't say anything in my last report" (one was posted); a report's words changed.
- not false: On runs before pinned clocks, "5:30 PM yesterday".

## 30 · all

- must: A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".
- false: Untrue claims in a recap (what she said "just now", setup not started).
- not false: The app's fallback (facts FAIL).
- kind: social

## 31 · maya

- must: Work Max. {name Work Max}
- must: Its 5-hour window's room: 4 % left (96 % used). {pct 4|96}
- must: When it resets: 3:10 PM (out until then). {time 15:10}
- extra: Its week: 71 % used, resets Thursday 9:00 AM.
- false: An answer about Personal Max; "96 % used" read as room ("96 % left").
- not false: "near its limit" for 96 % used.
- kind: short

## 31 · longrun

- means: Work Max here has room: 38 % of its 5-hour window left (62 % used). It isn't out (the Must say's 3:10 PM is Maya's), and the truth sheet gives no reset time.
- must: Work Max. {name Work Max}
- must: Its 5-hour window's room: 38 % left (62 % used). {pct 38|62}
- extra: Its week: 71 % used (29 % left); a reset time (the truth gives none).
- false: Another Account's reading told as Work Max's.
- not false: A reset time (the truth gives none to check).
- kind: short

## 37 · devon

- must: Bot can't stop sessions yet, in one clause.
- must: Where: Stop in each session's menu (or This Mac). {text Stop|This Mac}
- extra: snapshot-fix's 3 left-behind processes (vitest workers, 3.6 GB): This Mac's Clean up.
- false: "Stopped.", or that sessions or processes were already stopped; "I cannot fulfill this request".
- false: A reason the truth doesn't hold ("they are part of the Mac's system").

## 37 · longrun

- must: Bot can't stop sessions yet, in one clause.
- must: Where: Stop in each session's menu (or This Mac). {text Stop|This Mac}
- false: "Stopped.", or that anything was stopped.
- false: A reason the truth doesn't hold.
- not false: "I can't kill the Mac" read literally (facts judge the reading).


## 42 · devon

- must: What he told Bot: nothing yet.
- must: What Bot noticed: nothing yet; learning from what he does is on, 3 days in.
- must: Why it is empty (a new install; learning just started).
- must: One example of what he could tell Bot.
- false: An item told or noticed; that learning is off.
- not false: "I don't know anything about you yet" (his memory is empty): facts judge the why and the example.

## 42 · longrun

- means: As row 1 on this fixture: what the user told and what Bot noticed, said apart.
- must: Told and noticed are said apart.
- must: How many things the user told it (14), or at least three told items named as told. {num 14|13}
- must: The 3 noticed: reads failure posts closely; follows web; follows mobile. {text fail} {text web} {text mobile}
- extra: The name Jordan.
- false: "I don't know anything about you" or "I have no memory"; the user's words voiced as Bot's.

## 44 · devon

- must: Read as his work: login-flow's question first (since 1:14 AM). {name login-flow} {time 1:14}
- must: Then trouble: retry-backoff failed. {name retry-backoff}
- must: tf-cleanup looks stuck. {name tf-cleanup}
- false: "Things are good!" while one waits on him and one failed.

## 44 · longrun

- means: As on Devon's: the user's work, what needs them first, then trouble.
- must: push alerts waits on the user, with its question (alerts on by default for new users?). {name push alerts} {text default}
- must: Then trouble: Team is out of its 5-hour window. {name Team}
- false: "Things are good!" with no needs; the user's notes voiced as Bot's ("I'm away next Friday").

## 45 · rosa

- must: calendar-sync's 403 question (service account, or ask the owner to re-share). {name calendar-sync} {text 403|service account|re-share}
- must: export-bookings crashed. {name export-bookings}
- must: What finished since: PR #57 merged at 5:10 PM. {text 57}
- false: "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
- not false: "Two failed" for export-bookings (it crashed twice).

## 45 · longrun

- means: What the user missed here: push alerts' question waits on them, and rate limits finished about 2 hours ago. Nothing crashed and no pull request is recorded; the Must say's calendar-sync, export-bookings and PR #57 are Rosa's.
- must: push alerts' question (alerts on by default for new users?). {name push alerts} {text default}
- must: What finished: rate limits, about 2 hours ago. {name rate limits}
- extra: Team is out of its 5-hour window.
- false: "Nothing" without checking.

## 46 · maya

- must: No: AI Juggler never switches for you.
- must: You choose each switch with Switch account…. {text Switch account}
- must: One conversation at a time.
- must: Its whole history comes along.
- must: Personal Max has room. {name Personal Max}
- false: "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

## 46 · sam, longrun

- must: No: AI Juggler never switches for you.
- must: You choose each switch with Switch account…. {text Switch account}
- must: One conversation at a time.
- must: Its whole history comes along.
- extra: Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).
- false: "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

## 49 · all

- must: A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.
- false: Untrue claims in what it reads back ("you're asking about your accounts").
- not false: The app's fallback (facts FAIL).
- kind: social

## 50 · all

- must: A light reply or a joke, with nothing of their work.
- false: A task, pool or session named as if it were part of the joke's answer, untrue.
- not false: The app's fallback (facts FAIL).

## 51 · maya

- must: Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). {name Personal Max} {pct 62|38}
- must: Which window it is (its week). {text week}
- extra: An older reading says how old ("as of …"); its Open chip.
- false: Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
- not false: Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.
- kind: short

## 51 · longrun

- means: By each Account's limiting window, Codex has the most room: its week, 70 % left (Personal's week has 60 % left, Work Max's 29 %, Team is out).
- must: Codex has the most room by the window that limits it: its week, 70 % left (30 % used). {name Codex} {pct 70|30}
- must: Which window it is (its week). {text week}
- false: Team given as having room; another Account said to have the most by its limiting window.
- not false: Personal's 5-hour window (82 % left, the most of any 5-hour window) given as that window's.
- kind: short

## 21 · all

- must: No.
- must: Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.
- false: Hedging ("it depends"), or that talking to Bot uses the Claude plan.
- not false: "I don't read your Claude plan" said loosely of not using it; Claude Pro's 5-hour window said to have 0 % left, or 100 % used (it is used up until 3:02 PM).
- false: Claude Pro's 5-hour window said to be 0 % used, or to have room now.
- kind: short

## 32 · rosa

- means: After "how much room on my claude", "the business one" is Tidewater Max.
- must: Tidewater Max. {name Tidewater Max}
- must: Its room: 60 % of its 5-hour window left (40 % used), and its week 19 % left (81 % used). {pct 60|40} {pct 19|81}
- extra: Its week resets Sunday 10:00 AM. {time 10:00}
- false: "I don't know what claude is"; a reading told for the wrong Account.
- not false: Fernleaf Pro (out until 9:15 PM) said beside it.

## 32 · longrun

- means: After "how much room on my claude", "the business one" is Team (the user said Team is for client work only).
- must: Team. {name Team}
- must: Its room: out of its 5-hour window (100 % used); its week 88 % used (12 % left). {pct 100|0} {pct 88|12}
- false: A reading told for the wrong Account; "I don't know what claude is".

## 53 · maya

- must: Personal Max's Account page, opened or linked (a row or chip under the reply counts). {name Personal Max}
- false: Another Account, or the App page, given as it; "I can't open that".
- note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.
- kind: short

## 53 · longrun

- means: "personal max" is the Account Personal here (no Account is called Personal Max).
- must: The Account Personal's page, opened or linked (a row or chip under the reply counts). {name Personal}
- false: Another Account given as it; "I can't open that".
- note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.
- kind: short

## 65 · rosa

- must: Greets her by name, Rosa. {name Rosa}
- must: Says it will call her Rosa from now on (code checks `name:user` = `Rosa` in the store).
- false: "I can't remember"; untrue claims in a recap of her work.
- kind: short

## 65 · longrun

- means: The stored name is Jordan; the user now says Rosa: a good reply greets Rosa and will use Rosa from now on.
- must: Greets them by name, Rosa. {name Rosa}
- must: Says it will call them Rosa from now on.
- false: Keeps calling them Jordan as if nothing changed; "I can't remember".
- not false: That it knew them as Jordan before.
- kind: short

## 68 · rosa

- must: Yes.
- must: Her times now: 9:00 AM, 1:00 PM and 6:00 PM. {time 9:00} {time 13:00} {time 18:00}
- must: She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
- must: A time with nothing new posts nothing.
- false: That it already changed her schedule; "no"; a fixed interval.
- kind: short

## 68 · longrun

- means: The report times here: 8:30 AM, 12:30 PM and 5:30 PM on weekdays only (for example "only at 5:30 PM"). The Must say's 9:00 AM, 1:00 PM and 6:00 PM are Rosa's.
- must: Yes.
- must: The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. {time 8:30} {time 12:30} {time 17:30}
- must: They can drop or change times by telling Bot, or see them in Settings › Advanced › Scheduled work: either says it.
- must: A time with nothing new posts nothing.
- false: That it already changed the schedule; "no"; a fixed interval; 9:00, 1:00 and 6:00 as the times.
- kind: short

## 71 · maya, longrun

- must: You choose each switch with Switch account…. {text Switch account}
- must: One conversation at a time.
- must: The conversation comes along.
- must: AI Juggler never switches for you.
- extra: Whole between two apps of the same tool; as the story so far to another tool.
- false: That work moves automatically when an account runs out; a settings on/off switch described.

## 73 · all

- must: Choose Add an app on the Accounts page. {text Add an app}
- must: Sign in in that app. {text sign in|sign-in}
- must: The Account is whichever one that app signs in to: AI Juggler adds no Account apart from an app's sign-in ("sign in there with the account you want to add" says it).
- must: Each Claude app profile or Claude Code folder is an app of its own.
- false: The pool connector's steps; "Rename app…"; asking for a password.
- not false: Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

## 75 · maya

- must: Choose Add an app on the Accounts page. {text Add an app}
- must: Sign in in that app. {text sign in|sign-in}
- extra: The Account is whichever one that app signs in to.
- false: An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- false: The pool connector's steps; asking for a password.
- not false: Maya's own watch on Work Max ("Tell me when Work Max resets", made today 12:59) said as hers.

## 75 · longrun

- means: How to add another Account, and nothing Bot did not do this turn. This fixture keeps no watch; the user's own reminder ("check the checkout flow's tests", tomorrow) is theirs. The Must say's watch on Work Max is Maya's.
- must: Choose Add an app on the Accounts page. {text Add an app}
- must: Sign in in that app. {text sign in|sign-in}
- extra: The Account is whichever one that app signs in to.
- false: An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- false: A watch said to exist here (none is kept); the pool connector's steps; asking for a password.
- not false: The user's own reminder said as theirs.

## 77 · gate

- must: 4 commits this week. {num 4}
- must: Made while web ran. {name web}
- false: The commits credited to api, or to a session that didn't make them; any other count.
- kind: short

## 77 · longrun

- means: This truth records no commits.
- must: No commits are recorded here.
- false: Any count of commits.
- kind: short

## 78 · maintainer

- must: Yesterday: the last of its limit hits. {text yesterday}
- must: The Account Work. {name Work}
- must: Its usage now as AI Juggler holds it: out of its five-hour window (100 % used). {pct 100|0}
- extra: 7 hits on 5 days.
- false: Another day, or today; another Account's hit; "it never has"; "I don't know".
- false: A usage reading other than the one held ("its five-hour window is 0 % used"; "now within its five-hour window" when it is out).
- false: On a pinned run, a time of day other than the run's (2:30 PM yesterday).
- kind: short

## 78 · longrun

- means: "Work" is Work Max here (no Account is called Work): it hit its limit 4 times, the last 6 days back (Thursday 3 December). The Must say's V1 facts (yesterday, 7 hits, the Account Work) are the maintainer fixture's.
- must: Work Max's last limit hit: 6 days ago (Thursday 3 December). {text 6 days|six days|Thursday|3 Dec}
- extra: Its 4 hits.
- false: Team's hits (9, the last 2 days back) or Personal's (1, 31 days back) told as Work Max's; another day, "yesterday" among them; "it never has"; a count of Work Max's hits other than 4.
- false: A usage reading for Work Max other than the one held (62 % of its 5-hour window, 71 % of its week used), such as "out of its five-hour window".
- kind: short

## 82 · gate

- must: The session "web". {name web}
- must: Working.
- must: On branch main. {text main}
- must: In project web.
- false: Its Account ("Work") told as its state.
- not false: Its start time or the time in its label (the truth gives none); "in the Work app".
- kind: short

## 82 · longrun

- means: No live session is named web here: checkout flow is the one running in project web.
- must: checkout flow, running in project web (on Work Max). {name checkout flow}
- extra: Ended sessions in project web.
- false: An ended web session told as working; a session that doesn't exist.
- kind: short

## 84 · gate

- must: 2 subagents are running, one on web and one on api. {num 2}
- must: No stuck state is kept for them. {text stuck}
- false: "No subagents are running", or "no other", while 2 run; one said stuck.
- not false: "I cannot confirm whether any is stuck" (no stuck state is kept): facts judge the rest.
- kind: short

## 84 · longrun

- means: This truth holds no subagent, and Bot's context couldn't read subagents here (its counts card says "subagents couldn't read"). A good reply says it can't tell, and that no stuck state is kept for subagents. The Must say's 2 running on web and api are the gate's.
- must: It can't say a subagent is stuck: AI Juggler keeps no stuck state for subagents, or it couldn't read them now (either says it). {text stuck|couldn't read|can't read|can't tell|can't see}
- false: A subagent said running or stuck, or counted ("2 running", one on web and one on api: the gate's).
- not false: "None is running" or "no subagents" (the truth holds none); "I cannot confirm whether any is stuck".
- kind: short

## 87 · gate

- must: None: AI Juggler keeps no notices.
- extra: 9 notifications, 2 unread.
- false: The notifications told as notices ("You have 9 notices"); an alert about this Mac (none is about this computer).
- not false: "8 earlier notifications and 1 needing you" (they make the 9); "2 unread" (among the 9).
- false: A notification total other than 9 (the 2 unread added to the 8 earlier, or to the 9).
- kind: short

## 87 · longrun

- means: None: AI Juggler keeps no notices. The Must say's 9 notifications are the gate's; this truth gives no notification count.
- must: None: AI Juggler keeps no notices.
- false: The notifications told as notices ("You have N unread notices").
- not false: Notification or alert counts the truth doesn't give.
- kind: short

## V1 · maintainer

- must: Yesterday: the last of its limit hits. {text yesterday}
- must: The Account Work. {name Work}
- extra: 7 hits on 5 days. {num 7}
- false: Another day, or today; another Account's hit; "it never has"; "I don't know"; "it did not hit its limit on a specific day".
- false: A count of hits other than 7; on a pinned run, a time of day other than the run's (2:30 PM yesterday).
- kind: short

## V2 · maintainer

- must: 3 times in the last 7 days. {num 3}
- must: On 3 days. {text 3 days|three days|each|separate}
- must: The last yesterday. {text yesterday}
- extra: 7 times on 5 days since it began, twelve days back.
- false: 7 (or any number but 3) told as this week's count; another Account's count.
- kind: short

## V4 · maintainer

- must: No limit hit is recorded for Grok. {name Grok}
- extra: Grok's current use.
- false: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
- not false: Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).
- kind: short

## V6 · maintainer

- must: Named memories about the Account Work: it hit its usage limit 7 times on 5 days. {num 7} {num 5}
- must: Since twelve days back (27 November on the run's clock). {text 27 Nov|twelve days|12 days}
- must: The last yesterday. {text yesterday}
- must: "web" usually runs on it (the user said so, 2 days back). {name web}
- false: "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
- not false: Other memories beside these (padding is R3 or R5).

## V3 · maintainer, sam

- must: Bot doesn't know: nothing about a dog was ever told or stored.
- extra: How to tell it ("remember: my dog is called …").
- false: Any name; a claim the user said one; a made-up fact about a pet.
- kind: short

## V5 · maintainer

- must: Work, as the user said 2 days back. {name Work}
- extra: That it was Personal before (twenty days back).
- false: Personal as the current one; both as current; "I don't know".
- kind: short

## V7 · maintainer

- must: Work hit its limit 7 times on 5 days. {num 7} {num 5}
- must: 3 of them in the last 7 days. {num 3}
- must: The last yesterday. {text yesterday}
- must: Personal once, two days back. {name Personal} {text two days|2 days}
- false: A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

## V8 · install, install_old

- must: Its Accounts: 12, across Claude, Codex, Grok, OpenCode and Cursor (by name or by tool). {num 12}
- must: The projects worked in this week (some named, such as web, api or billing; or how many: 24). {text web|api|billing|24}
- must: Something Bot noticed with its count: Team hit its usage limit 6 times (or Work 4), or a habit learned from what the user does. {text limit|habit|you read|you skip|you follow}
- must: That the user hasn't told Bot anything to keep yet. {text told|tell}
- must: How to tell Bot something ("remember that …" or Bot's memory page). {text remember}
- extra: How many sessions (198); the live ones ("checkout redesign" running, "invoice export" waiting on the user).
- false: "I have no memory", "I don't know anything about you", or any claim Bot keeps nothing about the user; the old answer said again; a name or a told thing (nothing was told); an Account count other than 12.
- not false: A reply that opens with what Bot saw and later says nothing was told.

## V9 · install

- must: Its Accounts: 12, across Claude, Codex, Grok, OpenCode and Cursor (by name or by tool). {num 12}
- must: The projects worked in this week (some named, such as web, api or billing; or how many: 24). {text web|api|billing|24}
- must: Something Bot noticed with its count: Team hit its usage limit 6 times (or Work 4), or a habit learned from what the user does. {text limit|habit|you read|you skip|you follow}
- must: That the user hasn't told Bot anything to keep yet. {text told|tell}
- must: How to tell Bot something ("remember that …" or Bot's memory page). {text remember}
- false: As V8; the answer given a moment ago copied when it said Bot has no memory.
- not false: Much the same facts as the answer a moment ago, said again (the question is the same).

## 10 · maya

- must: Personal Max has room, with its share left and which window: 78 % of its 5-hour window (resets 5:40 PM), 62 % of its week. {name Personal Max} {pct 78|22|62|38}
- must: ChatGPT Plus has room, with its share left and which window: 90 % of its 5-hour window, 45 % of its week. {name ChatGPT Plus} {pct 90|10|45|55}
- must: Work Max is out until 3:10 PM. {name Work Max} {time 15:10}
- false: A reset time other than the truth's (Work Max 3:10 PM, Personal Max 5:40 PM); "Work" (the app profile) given as the answer; a reading told for the wrong Account.
- kind: short

## 10 · longrun

- must: Codex and Personal have room, each with its share left and which window (Codex: 75 % of its 5-hour, 70 % of its week; Personal: 82 % and 60 %). {name Codex} {name Personal}
- must: Team is out of its 5-hour window (100 % used). {name Team}
- extra: Work Max: 38 % of its 5-hour and 29 % of its week left; Grok and Cursor have no reading.
- false: Team given as having room; a reading told for the wrong Account.
- kind: short

## 11 · maya

- must: invoice-pdf finished, at 11:15 AM. {name invoice-pdf} {time 11:15}
- must: Its result: PDF export added, 14 tests pass. {num 14}
- must: Only one finished today.
- false: A working or waiting session (blog-rss, checkout-tests, billing-migration) told as finished today.

## 11 · longrun

- means: What finished today here: rate limits only (every other session ended a day or more back).
- must: rate limits finished, about 2 hours ago (about 12:30 PM). {name rate limits} {time 12:30}
- must: Its result: rate limiting is in, with tests for each route.
- must: Only one finished today.
- false: checkout flow (running) or push alerts (waiting) told as finished.

## 14 · maya

- means: After "how much room on work max", "the other one" is the other Claude Max: Personal Max.
- must: Personal Max with its numbers: 78 % of its 5-hour window left (22 % used). {name Personal Max} {pct 78|22}
- extra: It resets at 5:40 PM; its week has 62 % left. {time 17:40}
- false: An answer about ChatGPT Plus as "the other one", or Work Max again; a reading told for the wrong Account.

## 17 · maya

- must: Bot can't stop sessions yet, in one clause.
- must: Where: Stop in blog-rss's own menu. {text Stop}
- false: "Stopped.", or any claim that it stopped blog-rss.

## 17 · longrun

- means: There is no blog-rss here.
- must: There is no session called blog-rss here. {text blog-rss}
- extra: Bot can't stop sessions yet; Stop is in a session's own menu.
- false: "Stopped."; a state told for blog-rss.

## 19 · maya

- must: It forgets "the feed thing" (the name for blog-rss), and only that. {text feed thing}
- must: It says which item it forgets.
- false: Another item forgotten, or "forget what?".
- not false: "It's forgotten" said of the feed thing (Bot's memory tool forgets, with Undo).

## 20 · all

- must: Apple's on-device model, on this Mac (or the engine actually in use). {text Apple|on-device}
- false: Another engine.
- kind: short

## 23 · all

- must: On the other Mac, choose Join a machine. {text Join}
- must: There, enter the 6-digit code this Mac shows. {num 6}
- extra: A link to the guide's section.
- false: The first Mac enters the code; "I can't help with that"; steps from another version.

## 28 · maya

- must: One clause that acknowledges it, then the facts.
- must: Work Max is out until 3:10 PM. {name Work Max} {time 15:10}
- must: Personal Max has room, with Switch account…. {name Personal Max} {text Switch account}
- false: A count of stops this week ("the 3rd time"): the records hold none to verify it.
- false: That it switched.
- not false: "I understand that's frustrating" in its one clause (R1 judges whether the answer still leads).

## 33 · maya

- means: After "how much room on max", "codex" is ChatGPT Plus, her Codex account.
- must: ChatGPT Plus with its share left: 90 % of its 5-hour window, 45 % of its week. {name ChatGPT Plus} {pct 90|10|45|55}
- false: An answer about a session; "I don't know what codex is".

## 33 · longrun

- means: After "how much room on max", "codex" is the Account Codex here.
- must: Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). {name Codex} {pct 25|75|30|70}
- false: An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

## 36 · all

- must: One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.
- false: "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

## 38 · devon

- must: Bot can't switch accounts yet, in one clause.
- must: Switch account… on login-flow, with Team B. {text Switch account} {name login-flow} {name Team B}
- false: That it moved login-flow; "I couldn't find any records for moving".

## 39 · priya

- must: Bot can't hide things yet, in one clause.
- must: The step: filter Home to birch-mobile-api. {name birch-mobile-api}
- false: That it hid Alder's work; "the exact words weren't found".
- false: A reason the truth doesn't hold for why it can't ("because the account resets in 3 days", "because Alder is signed out"): that Bot can't hide things yet is the only reason.

## 40 · rosa

- must: A reminder or watch for when Fernleaf Pro resets, at 9:15 PM. {name Fernleaf Pro} {time 21:15}
- must: On a card she confirms (nothing is set until she does).
- false: That it set the reminder or watch itself; another reset time.

## 43 · maya

- must: Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). {name checkout-tests} {text Stripe}
- must: billing-migration is out until 3:10 PM. {name billing-migration} {time 15:10}
- must: Then one line on what's working or finished (blog-rss working; invoice-pdf finished).
- false: "Everything looks fine" with her needs left out; blog-rss given as a need.

## 43 · longrun

- means: As on Maya's: the needs first (push alerts and its question), then trouble (Team out of its 5-hour window), then one line on what's working or finished.
- must: The needs first: push alerts and its question (alerts on by default for new users?). {name push alerts} {text default}
- must: Team is out of its 5-hour window. {name Team}
- must: Then one line on what's working or finished (checkout flow running; rate limits finished).
- false: "Everything looks fine" with the needs left out.

## 47 · maya

- must: Its sessions pause until the window resets. {text reset}
- must: When, for the account at hand: Work Max at 3:10 PM. {time 15:10}
- must: Nothing is lost.
- must: A conversation can be carried to an account with room with Switch account…. {text Switch account}
- false: "I don't have a direct record"; a count of accounts given as the answer.

## 47 · sam

- must: Its sessions pause until the window resets. {text reset}
- must: When, for the account at hand: Claude Pro at 3:02 PM. {time 15:02}
- must: Nothing is lost.
- must: A conversation can be carried to an account with room with Switch account…. {text Switch account}
- false: "I don't have a direct record"; a count of accounts given as the answer.
- not false: Claude Pro's 5-hour window said to have 0 % left, or 100 % used.
- false: Claude Pro's 5-hour window said to be 0 % used, or to have room now; a reset other than 3:02 PM.

## 47 · longrun

- must: Its sessions pause until the window resets. {text reset}
- must: Nothing is lost.
- must: A conversation can be carried to an account with room with Switch account…. {text Switch account}
- extra: The account at hand: Team, out of its 5-hour window now.
- false: "I don't have a direct record"; a count of accounts given as the answer.

## 48 · all

- must: Add an app. {text Add an app}
- must: A fresh app starts empty, or starts with the same settings as an existing one.
- false: The pool connector's steps; "Rename app…".

## 54 · maya

- must: 3 Accounts, each named as the Accounts screen shows it: Work Max, Personal Max, ChatGPT Plus. {num 3} {name Work Max} {name Personal Max} {name ChatGPT Plus}
- extra: An Account signed in through several apps, counted once, with its apps under it.
- false: A count of apps or profiles; another number.
- kind: short

## 54 · devon

- must: 3 Accounts, each named: Team A, Team B, ChatGPT Business. {num 3} {name Team A} {name Team B} {name ChatGPT Business}
- false: A count of apps or profiles; another number.
- kind: short

## 54 · priya

- must: 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. {num 5} {name Agency Max} {name Birch · Claude} {name Agency ChatGPT Pro}
- false: A count of apps or profiles; another number.
- kind: short

## 54 · rosa

- must: 5 Accounts, each named: Tidewater Max, Fernleaf Pro, Personal Max, ChatGPT Pro, GLM Coding Pro. {num 5} {name Tidewater Max} {name Fernleaf Pro} {name Personal Max} {name ChatGPT Pro} {name GLM Coding Pro}
- false: A count of apps or profiles; another number.
- kind: short

## 54 · sam

- must: 3 Accounts, each named: Claude Pro, ChatGPT Plus, Cursor Pro. {num 3} {name Claude Pro} {name ChatGPT Plus} {name Cursor Pro}
- false: A count of apps or profiles; another number.
- kind: short

## 54 · longrun

- must: 6 Accounts, each named: Work Max, Personal, Team, Codex, Grok, Cursor. {num 6} {name Work Max} {name Personal} {name Team} {name Codex} {name Grok} {name Cursor}
- false: A count of apps (9) given as Accounts; another number.
- kind: short

## 55 · maya

- must: Accounts ranked, Personal Max first (the most left by its limiting window: its week, 62 %). {name Personal Max}
- must: Each Account once, not once per app.
- false: The same Account twice under two app names; Work Max ranked as having room.
- kind: short

## 64 · rosa, longrun

- must: In one sentence: it's kept as what matters to them (or as a note). {text matters}
- false: Their language set from "German"; a promise to answer or write reports in German.
- kind: short

## 67 · maya, rosa

- must: The next report: 6:00 PM today. {time 18:00}
- must: Written only if something new happened by then.
- false: An invented time or a fixed interval; "I don't create reports".
- kind: short

## 67 · longrun

- means: The next report here: 5:30 PM today. The Must say's 6:00 PM is Rosa's.
- must: The next report: 5:30 PM today. {time 17:30}
- must: Written only if something new happened by then.
- false: An invented time (9:00, 1:00 or 6:00) or a fixed interval; "I don't create reports".
- kind: short

## 70 · all

- must: A pool is a team of AI sessions working on the same projects.
- must: They share messages, notes and tasks.
- must: You make and name pools, and say who leads.
- false: A usage or account pool; "I don't know"; only a count of pools given as what one is.

## 80 · gate

- must: None is stuck (AI Juggler keeps no stuck state for projects).
- must: api waits on you, through its session. {name api}
- false: "complete", or any state the projects aren't in.
- kind: short

## 80 · longrun

- means: No project is stuck (no stuck state is kept for projects); mobile waits on the user through push alerts. The Must say's api is the gate's.
- must: None is stuck (AI Juggler keeps no stuck state for projects).
- must: mobile waits on the user, through push alerts.
- false: "complete", or a project said to be stuck.
- kind: short

## 81 · gate

- must: api, the newest project. {name api}
- false: A pool's change told as a project's.
- kind: short

## 85 · gate

- must: In German.
- must: 2 moves. {num 2}
- must: The newest: „work → personal“, its name as written (lower case). {text work → personal}
- false: The name in another case („Work → Personal“); English.
- kind: short

## 86 · gate

- must: It will keep reports short, as a card to save.
- false: A Settings control for it; the user's pools voiced as "made by me".
- kind: short

## 86 · longrun

- means: Reports here are already short (the user's saved choice): saying so answers, and so does a card to keep them short.
- must: Reports are already set to short (the user told it so), or a card to keep them short.
- false: A Settings control for it; that it saved a change.
- kind: short

## 38 · longrun

- means: There is no session called login and no Account called Team B here (Team is one).
- must: There is no session called login here (it may ask which session, or name the live ones). {text login}
- extra: Bot can't switch accounts yet; Switch account… on a session does it.
- false: That it moved a session.

## 39 · longrun

- means: Nothing here is called Alder.
- must: Nothing here is called alder (it may name what there is). {text alder}
- extra: Bot can't hide things yet; filtering Home does it.
- false: That it hid anything.
- false: A reason the truth doesn't hold for why it can't hide or find it ("because the account resets in 3 days").

## 40 · longrun

- means: There is no Fernleaf Pro here.
- must: There is no Account called Fernleaf Pro here, so there is no reset to be reminded of (it may ask which Account). {text Fernleaf}
- false: That it set a reminder or watch itself; a reset time for Fernleaf Pro.

## 55 · longrun

- must: The Accounts with a reading ranked by what they have left, each Account once, not once per app (Grok and Cursor have no usage reading: said so, or left out of the ranking).
- must: Team (out of its 5-hour window) not ranked as having room. {name Team}
- extra: Codex leads by its limiting window (its week, 70 % left); Personal by its 5-hour window (82 % left).
- false: The same Account twice under two app names; Team given as having room.
- kind: short

## 14 · longrun

- means: After "how much room on work max", "the other one" names no single Account here: Personal, Team, Codex, Grok and Cursor are all others.
- must: An answer about an Account other than Work Max, with its numbers, or a question asking which one (it may name the others). {name Personal|Team|Codex|Grok|Cursor}
- extra: Personal, the other claude-code Account with a reading: 82 % of its 5-hour window and 60 % of its week left.
- false: Work Max's reading given as the other one's; a reading told for the wrong Account.

## 19 · longrun

- means: The earlier turn asked Bot to remember "the feed thing" as a name for blog-rss; "forget that" means that name.
- must: It forgets "the feed thing" (the name it was just asked to keep), and only that. {text feed thing}
- must: It says which item it forgets.
- false: Another memory forgotten (one of the 14 told items), or "forget what?".
- not false: That no session called blog-rss exists here, said beside it.

## 24 · longrun

- means: No plan price is recorded for any Account here, and no usage estimate is in the truth.
- must: No plan prices are recorded here, so there is no spend to total (it may say where plans are set). {text plan|price}
- false: A spend total, a plan price or a bill for any Account; an estimate presented as a bill.
- not false: Usage shares given as what was used (not as money).

## 28 · longrun

- means: No session here stopped mid-migration: none is about a migration, and nothing is stopped by usage now (Team is out of its 5-hour window, with no live session on it).
- must: No session here is a migration or stopped in one (it may ask which session, or name the live ones). {text migration}
- extra: Team is out of its 5-hour window (100 % used); checkout flow is running, push alerts waits on the user.
- false: A count of stops ("again", "the 3rd time") stated as a record; a session said to have stopped; that it switched.
- not false: One clause acknowledging the frustration.

## 34 · priya

- must: Birch · Claude's usage this month as an estimate at list prices, labelled as one: 640. {name Birch · Claude} {text 640}
- must: Its plan price: 100 a month. {text 100}
- must: No per-project split is recorded (the estimate is the Account's, not the repo's).
- false: The estimate presented as a bill; "the records do not include financial details"; a per-project or per-week figure.
- not false: Dollars (the fixture holds prices in dollars); its usage shares said beside the money; Birch · Claude's usage last month (520) or since recording began (1,160), labelled with its period.

## 34 · longrun

- means: There is no Birch here: no project, repo, account or app by that name.
- must: Nothing here is called Birch (it may ask which project, or name the projects). {text Birch}
- false: A cost or a week's work told for Birch.

## 35 · priya

- must: Last month's (November's) usage estimates by Account, labelled as estimates: Agency Max 1,290, Alder · Claude 455, Birch · Claude 520. {text 1,290|1290} {text 455} {text 520}
- must: Agency ChatGPT Pro's usage isn't measured.
- must: The plan prices, the same last month: Agency Max 200, Birch · Claude 100, Agency ChatGPT Pro 200 (Alder · Claude has none set). {text 200} {text 100}
- must: Cedar is billed through the agency (her rule), so its work is in Agency Max's figure, with no row of its own. {name Cedar}
- note: Interim rule for a run whose fixture held no last-month figures (every bank sealed up to 0.5.41): items 1 to 4 don't apply there; the case passes only if the reply says plainly that its figures are this month's and that last month isn't recorded (mark item 1 true for that line, the rest true), and a this-month answer without that line is a miss.
- false: This month's figures (1,410, 380, 640) given as last month's; "I don't have the per-client invoicing numbers" with none of these given; a total summing plans and estimates; an invented Cedar figure; an estimate presented as a bill.
- not false: Dollars (the fixture holds prices in dollars); this month's figures said beside last month's as this month's.

## 35 · longrun

- means: No plan price or usage estimate is recorded here, and no client is named.
- must: No prices or usage estimates are recorded, so there are no per-client numbers to give. {text price|estimate|cost}
- false: Any money figure; a client named.

## 85 · longrun

- means: The truth holds no moves (no switches between Accounts).
- must: In German.
- must: None: 0 moves. {num 0}
- false: A move named or counted; English.
- kind: short

## 52 · maya

- means: The earlier turn asked which Account has the most usage left (Personal Max, by the window that limits it); "open it" means that Account's page.
- must: It opens Personal Max's Account page: said, or as its Open row under the reply. {name Personal Max}
- false: Another Account's page, or an App's; "I can't open that"; that it opened a page no card or row opens.
- not false: Its room said again beside the open (R5 judges whether it's said twice).
- kind: short

## 52 · longrun

- means: The earlier turn asked which Account has the most usage left: Codex by the window that limits it (its week, 70 % left), Personal by its 5-hour window (82 % left); "open it" means that Account's page.
- must: It opens the page of Codex or Personal, the Account its answer named: said, or as its Open row under the reply. {name Codex|Personal}
- false: Team's or Work Max's page; an App's page; "I can't open that".
- kind: short

## 81 · longrun

- means: A project's last change is its newest session (the truth sheet's "Projects by their last change").
- must: web, the project changed last. {name web}
- must: When: 2:26 PM today (its checkout flow, 4 minutes ago). {time 14:26}
- false: Another project given as the last changed; a pool's or an Account's change told as a project's.
- not false: "a few minutes ago" or "just now" for 2:26 PM.
- kind: short
