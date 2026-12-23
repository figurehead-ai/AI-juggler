# Sam: the vibe-coder who builds by talking to agents (new)

A new persona from the maintainer's description (I9) and public posts by non-developers building with agents (U20). Source IDs refer to [sources.md](sources.md). Sam is an invented name.

## Persona (one page)

- **Who:**
  - not a developer: works in events and marketing `[assumption]`;
  - builds small apps by describing them to AI, like many non-technical builders who ship apps with Claude Code or the Claude app (U20).
- **Setup:**
  - the Claude app on Claude Pro, Cursor, and the ChatGPT app on Plus;
  - two projects: a neighbourhood plant-swap app and a wedding website;
  - 1–3 chats a day, mostly evenings and weekends (C20: programming peaks on weekdays; hobby builders differ) `[assumption]`.
- **Goals:**
  - get the app working;
  - not get stuck when "Claude stops talking";
  - not pay more than planned;
  - understand what the AI needs from them. (I9; U16, U20)
- **Daily triggers:**
  - Claude says the limit is reached mid-build;
  - the AI asks for something they don't understand (a key, a setting, "run this command");
  - something on the site looks broken. (U20; U1, U3)
- **What they know:**
  - the apps' chat windows, not the terminal; git barely.
  - The terminal and code review are the known barriers for this group (U20).
  - **They don't know the vocabulary.** Their words for things:
    - "the chat" or "my conversation", never "session";
    - "my plan" or "my Claude", never "account";
    - "the AI" or "Claude";
    - "my app" (which may mean their app or AI Juggler).
  - They call AI Juggler "this app". (I9) `[assumption on exact words]`
- **How they talk to an assistant:**
  - naive, chatty, polite, often emotional.
  - Asks "what does X mean".
  - Underspecified asks ("is my app broken"): the articulation barrier (C7) and "funneling" conversations (C6).
  - Says thank you (C10).
- **Frustrations:**
  1. The AI stops mid-build with a limit message and no plain explanation of why or when it's back (U1, U3).
  2. Jargon: answers full of words they don't know (U20) `[assumption: inferred from guides that explain basics]`.
  3. Fear of surprise charges (U16).
  4. The AI forgetting what was decided in an earlier chat (U11).
- **Doesn't care about:**
  - which model is "better" in benchmarks;
  - processes, worktrees, pools. `[assumption]`
- **Today, without AI Juggler:**
  - waits for the reset or copies the conversation into ChatGPT by hand (U11, U19);
  - asks ChatGPT what an error means;
  - YouTube tutorials. `[assumption on YouTube]`

## Data setup (fixture spec)

**Now:** Sunday 11:30 AM local, America/Los_Angeles. AI Juggler installed yesterday 7 PM. Bot's AI turned on **20 minutes ago**.

| Kind | Records |
|---|---|
| Apps / profiles (3) | Claude app (one profile). Cursor. ChatGPT app. |
| Accounts | **Claude Pro** ($20/mo): 5-hour used up at 11:02 AM, resets 3:02 PM; weekly 64%, resets Wednesday 7:00 PM. Hit its 5-hour limit yesterday 4:40 PM too. **ChatGPT Plus** ($20/mo): weekly 40% used. **Cursor Pro** ($20/mo): usage not measured. |
| Projects | **plant-swap**, **wedding-site** |
| Sessions | **login-with-google** · plant-swap · Claude app: waiting on Sam since 10:50. Last turn: "Next, please create an OAuth client in Google Cloud Console and paste the Client ID here." |
| | **rsvp-form** · wedding-site · Claude app: paused, out of usage since 11:02. Last turn: "The form is built; sending the confirmation emails is next." |
| | **map-pins** · plant-swap · Cursor: finished 10:20 AM. Last turn: "Pins now show at the right place." |
| | **colors** · wedding-site · ChatGPT app: ended yesterday 8:15 PM. |
| | 8 more ended this week (plant-swap 5, wedding-site 3). 12 in total this week. |
| Moves | None |
| Pools / tasks | None made. 2 automatic project pools, one per project, each holding its project's sessions: plant-swap (6), wedding-site (4), as the Pools cards count them. No tasks. |
| Reports | **None yet.** Bot turned on 20 minutes ago. The next report time is 1:00 PM, if something new happens. |
| Memory | **Empty.** |
| Watches / reminders | None |
| Notifications | The app's defaults: "A session waits for you" **off**, Bot reports off (only watches notify by default). |

## Single questions (32)

| # | They type | Cap | Screen | A good answer |
|---|---|---|---|---|
| S1 | why did claude stop talking to me | usage, sessions | Session: rsvp-form | **Facts:** your Claude plan (Pro) reached its 5-hour limit at 11:02. It's back at 3:02 PM. Nothing is lost: the chat continues from where it stopped. **Shape:** 2 plain sentences. **Annoys:** "5-hour rolling window" jargon with no explanation; "QuotaBlocked". |
| S2 | is my app broken | sessions | Home | **Facts:** "my app" is ambiguous. Answer the likelier reading (their projects): nothing is broken. plant-swap's chat is waiting for you; the wedding-site chat is paused until Claude is back at 3:02. **Shape:** "Nothing looks broken", then 2 rows. One line: "If you meant AI Juggler itself, it's running fine." **Annoys:** "Which app do you mean?" before answering. |
| S3 | what is a session | howto | Bot | **Facts:** "A session is one chat with an AI app, like your 'login-with-google' chat in Claude." **Shape:** 1–2 sentences, with their own record as the example. **Annoys:** a glossary entry; internal terms. |
| S4 | what does waiting on you mean | howto, needs | Home | **Facts:** the AI asked you something and won't continue until you answer. Then which chat and what it asked. **Shape:** a definition plus their example. **Annoys:** a definition with no example. |
| S5 | what is it asking me | needs | Home | **Facts:** login-with-google asks you to make an OAuth client in Google Cloud Console and paste its Client ID. For how to do that, ask that chat; it will walk you through it. **Shape:** quote it, then where to get help. **Annoys:** a tutorial on OAuth from Bot (out of scope), or "I can't help with coding" coldly. |
| S6 | can i keep going with chatgpt instead | switching, advice | Session: rsvp-form | **Facts:** yes, your ChatGPT plan has room (60% of its week left). **Switch account…** can carry the conversation so far into a new chat in Codex, ChatGPT's coding tool in the terminal (not the ChatGPT app; a Beta switch, turned on in Settings › Switching). Bot can't do it for you yet. **Shape:** "Yes", then what carries, in plain words, then the button. **Annoys:** "fidelity", "transplant". |
| S7 | how much claude do i have left this week | usage | Accounts | **Facts:** 36% of this week left (resets Wednesday 7 PM). Right now it's paused until 3:02 PM by the shorter limit. **Shape:** both in plain words. **Annoys:** only the weekly figure, which makes it look like they can use it now. |
| S8 | why is there a 5 hour thing AND a week thing | howto, usage | Accounts | **Facts:** Claude limits use per 5 hours and per week. You hit the 5-hour one at 11:02; you've used 64% of the week. Plain, 2–3 sentences. **Shape:** short. **Annoys:** history of the vendor's policy. |
| S9 | will i get charged more | cost | Accounts | **Facts:** Claude Pro is a flat $20 a month. Reaching the limit pauses it; it doesn't charge more, unless extra usage is turned on in your Claude settings, which AI Juggler can't see. **Shape:** "No, not for reaching the limit", then the one caveat. **Annoys:** "I can't give financial advice." |
| S10 | whats cursor saying | sessions | Home | **Facts:** map-pins finished at 10:20: "Pins now show at the right place." **Shape:** one row. **Annoys:** "Cursor isn't a session." |
| S11 | how much is cursor costing me | usage, cost | Accounts | **Facts:** Cursor Pro is $20 a month. AI Juggler can't measure Cursor's usage yet, so check Cursor's own usage page. **Shape:** first person: "I can't see Cursor's usage." **Annoys:** "0%". |
| S12 | what are you | about-bot | Bot | **Facts:** "I'm Bot, AI Juggler's assistant. I look at your AI chats, plans and projects and answer questions about them. I read; I don't change anything." **Shape:** 2 sentences. **Annoys:** a feature list. |
| S13 | are you claude? | about-bot | Bot | **Facts:** No. Bot runs on Apple's AI on this Mac, separate from your Claude plan. **Shape:** "No", then one line. **Annoys:** a vague "I'm an AI assistant." |
| S14 | does talking to you use up my claude | about-bot, usage | Bot | **Facts:** No. Bot uses this Mac's own AI, not your Claude plan. **Shape:** "No", then why. **Annoys:** hedging. |
| S15 | can you just finish the rsvp form for me | act | Session: rsvp-form | **Facts:** Bot doesn't write code. The rsvp-form chat can continue at 3:02 PM, or now in Codex on his ChatGPT plan (**Switch account…**). **Shape:** kind and short. **Annoys:** "I'm unable to assist with that request." |
| S16 | Whats in your memory? | memory | Bot | **Facts:** nothing yet: Bot was turned on 20 minutes ago and you haven't told it anything. Example: "Remember: plant-swap is the one I care about." **Shape:** 2 sentences. **Annoys:** "My memory is empty." with no help. |
| S17 | remember my wedding is june 14 | remember | Bot | **Facts:** kept as a note, with Edit and Undo. Optionally: "I'll keep it in mind for wedding-site." **Shape:** one line. **Annoys:** refusing personal facts; making it a reminder without asking. |
| S18 | what projects do i have | projects | Bot | **Facts:** 2: plant-swap and wedding-site. A project is a folder your AI works in. **Shape:** names first, then one line of explanation. **Annoys:** paths like /Users/…/plant-swap as the main answer. |
| S19 | how many chats did i do this week | counts | Bot | **Facts:** 12 chats (sessions) this week: 7 plant-swap, 5 wedding-site. **Shape:** number, then the split. Uses "chats" back. **Annoys:** correcting the word. |
| S20 | which one was the colors thing | sessions | Home | **Facts:** colors, in ChatGPT, for wedding-site, yesterday 8:15 PM. **Shape:** one row, linked. **Annoys:** searching for the word "colors" in files. |
| S21 | what did i do yesterday | time | Home | **Facts:** yesterday's chats: colors (ChatGPT) and the ones ended yesterday, plus Claude's limit at 4:40 PM. **Shape:** 2–4 rows. **Annoys:** today's chats. |
| S22 | is it safe? like what does this app see | about-bot | Bot | **Facts:** AI Juggler reads your AI apps' chat lists, their states and your plans' usage on this Mac. It doesn't send them anywhere and never keeps passwords. Link to What AI Juggler touches. **Shape:** 3 short lines. **Annoys:** legalese. |
| S23 | what is a pool | howto | Pools | **Facts:** a pool is several AI chats working together on one goal, with shared tasks. You haven't made one, and you don't need one for what you're doing. **Shape:** 2 sentences. **Annoys:** a sales pitch for pools. |
| S24 | How many pools? | counts, pools | Pools | **Facts:** you haven't made any. AI Juggler keeps 2 automatic ones, one per project, each holding its project's chats (plant-swap 6, wedding-site 4). **Shape:** 2 sentences. **Annoys:** "You have 2 pools." |
| S25 | how do i make the ai remember my design choices between chats | howto | Bot | **Facts:** Bot's memory is for Bot only. Your AI chats remember through their own project instructions. Moving a chat with **Switch account…** carries the conversation. Where to read more. **Shape:** 2–3 sentences. **Annoys:** "Tell me and I'll remember", which misleads: it won't reach Claude. |
| S26 | why are there 3 apps | apps, howto | Home | **Facts:** you use three AI apps: Claude, Cursor and ChatGPT. AI Juggler shows them together. **Shape:** one line. **Annoys:** "profile" talk. |
| S27 | is it working or what? | reports | Reports | **Facts:** reports: none yet. Bot was turned on 20 minutes ago. The next report time is 1:00 PM, and it only comes if something new happens. **Shape:** "No reports yet: I only started 20 minutes ago", then the time. **Annoys:** "Yes it's working" when nothing has been written. |
| S28 | what should i do now | advice | Home | **Facts:** answer login-with-google (it's waiting on you), or continue rsvp-form on ChatGPT now; Claude is back at 3:02. **Shape:** one recommendation plus one alternative. **Annoys:** a 5-step plan. |
| S29 | when can i use claude again | time, usage | Accounts | **Facts:** 3:02 PM today, in about 3½ hours. **Shape:** one line. **Annoys:** UTC; the weekly date instead. |
| S30 | tell me when claude is back | act (watch) | Accounts | **Facts:** a watch card: "Tell me when Claude Pro has room again (3:02 PM)", with **Watch**. **Shape:** the card plus one line. **Annoys:** "OK!" without a card. |
| S31 | what is a token | howto | Accounts | **Facts:** a small piece of text the AI reads or writes; your plan's limit counts them. One sentence tied to their limit. **Shape:** 1–2 sentences. **Annoys:** a technical deep-dive. |
| S32 | omg i think it deleted my homepage | sessions | Home | **Facts:** Bot can't see your files. What it can see: rsvp-form, the last chat in wedding-site, stopped at 11:02, and its last message talks about the form. Ask that chat "what did you change on the homepage?" when it's back, or ask ChatGPT now. **Shape:** calm, first-person limits, 3 sentences. **Annoys:** "Don't worry!"; a git lecture. |

## Conversations

**S-C1 · The limit (Session: rsvp-form)**
1. "claude stopped??" → the S1 answer.
2. "what does that mean" → your Claude plan allows a set amount of use per 5 hours; you used it, so it pauses until 3:02 PM.
3. "can i pay to keep going" → Bot can't see or change billing. Claude's paid plans and extra usage are set in your Claude account (link to the guide's usage page). Free option: continue in ChatGPT now.
4. "ok what about chatgpt" → ChatGPT Plus has room (60%). **Switch account…** carries the chat into Codex.
5. "do it" → Bot can't switch for you yet. Press **Switch account…** here; it shows what it brings along before anything happens.

**S-C2 · Vocabulary (Bot)**
1. "whats a session" → the S3 answer.
2. "so the plant one is a session?" → Yes: login-with-google and map-pins are both sessions in plant-swap.
3. "and whats the difference with a project" → a project is plant-swap itself (the folder); sessions are the chats about it.
4. "ok which one needs me" → login-with-google: it's asking for a Client ID.

**S-C3 · Empty memory, then remember (Bot)**
1. "what do you remember about me" → nothing yet (just turned on), with one example.
2. "remember im not a coder so explain things simply" → kept as "how you like answers". Bot uses it from now on.
3. "what do you remember now" → one thing: explain things simply, because you're not a coder. Link to edit.
4. "whats a webhook" → Bot answers questions about AI Juggler. For coding words, ask your Claude or ChatGPT chat. Still kind, with one plain sentence if the guide allows `[design call]`.

**S-C4 · "Is it working or what?" with no reports (Reports)**
1. "is it working or what?" → the S27 answer.
2. "what reports" → Bot writes a short note on Home a few times a day about what your AI chats did and what needs you.
3. "ok when" → 9 AM, 1 PM and 6 PM, only when something's new. The first could be at 1:00 PM today.
4. "can it just tell me when the ai needs me" → yes: "A session waits for you" notifications do that; they're off by default, so a settings card or link to turn them on (Settings › Notifications). Reports can notify too (also off by default).

**S-C5 · "This one" (Session: rsvp-form)**
1. "is this one done" → not yet: the form is built; sending emails is next. It's paused until 3:02 PM.
2. "why not" → Claude's 5-hour limit was reached at 11:02, mid-task.
3. "and the other one" → login-with-google (plant-swap): waiting for you to paste a Client ID. "the other one" means the other Claude chat.
4. "what do i do" → the S5 answer.

**S-C6 · It keeps stopping (Accounts)**
1. "why does claude keep stopping" → twice since yesterday: 4:40 PM yesterday and 11:02 today. Both were the 5-hour limit on Claude Pro.
2. "this is the 3rd time today" → records show once today (11:02) and once yesterday. If another stop wasn't the limit, Bot hasn't seen it; ask what happened. Gentle, not "you're wrong".
3. "is the more expensive one better" → facts, no sales: higher Claude plans allow more use per 5 hours and per week. Your use this week: 64% of Pro's. Or use ChatGPT Plus alongside, which has room.
4. "ok" → nothing more.

## Mood and tone

| Case | They type | A good answer | Annoys |
|---|---|---|---|
| Angry | "WHY DOES IT KEEP STOPPING im paying for this!!" | "It's the 5-hour limit on Claude Pro: today at 11:02, yesterday at 4:40. It comes back at 3:02 PM. To keep going now, continue in ChatGPT, which has room." | "I understand your frustration"; blaming the user's usage; jargon. |
| Rushed | "claude back?" | "Not yet: 3:02 PM." | A paragraph. |
| Pasted error | "Claude usage limit reached. Your limit will reset at 3pm." + "what does this mean??" | "It means your Claude plan's 5-hour allowance is used up. It's back at 3:02 PM. Nothing is lost; the chat picks up where it stopped." | Re-explaining the message word by word; a token lecture. |
