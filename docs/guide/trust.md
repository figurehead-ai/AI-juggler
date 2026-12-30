# What AI Juggler touches

<!-- asks: What does AI Juggler read on my Mac? | Does it send my conversations anywhere? | Is it safe to use with my accounts? | Does it change my files or settings? | Where do I find the privacy details? | Does it break my AI provider's terms? -->

AI Juggler sits next to your coding tools and your accounts, so you should know exactly what it reads, changes and sends. This page says it.

The same list is in the app: More › **Privacy**, and Settings › Privacy links to it.

## In short

It reads your tools' own files on this Mac to show what's open and what
happened, but never the passwords, tokens or keys they keep, with one
exception for Kimi Code's limits. It changes your setups and projects only
when you apply or turn on a change that says so first, and stops a process
a session left running only after checking it. AI Juggler itself makes no
requests to Anthropic, OpenAI or any other AI provider; to read limits, it
can have your own tools ask theirs: Claude Code's usage check, Kimi Code's
server, or a closed Claude app profile it opens while you're away. It
checks for updates and configuration, and sends usage statistics or crash
reports only if you turn them on. Each part is spelled out below: [what it
reads](#what-it-reads-on-your-mac-only), [changes](#what-it-changes) and
[sends](#what-it-sends), and [what it never does](#what-it-never-does).

## What it reads, on your Mac only

- It never reads the passwords, tokens or API keys your tools keep, or the tools' Keychain items, with one exception: Kimi Code's server.token, for a Kimi Code account's limits (below). It reads only whether you're signed in, and as which account: its email and organisation.
- From Claude Code's settings.json it reads only the settings it needs, each one named in its code.
- With crash reports on, it looks through macOS's new crash reports for AI Juggler's own, and keeps only what failed and where.
- If you use Claude Squad or Vibe Kanban, it reads their own lists for which repository each of their worktrees belongs to and which config folders their profiles use, and nothing else they keep. It never opens their sign-in or key files.
- To show what's open, it reads each tool's own session files: Claude Code's list of running sessions, and from the Claude app only each session's ids, folder, title, times, archived mark and status word, never its summaries. For the Codex app it reads which of its files the app has open. It never reads a running program's environment, where the Claude app keeps a sign-in token.
- For a Claude account's limits, it reads three of Claude's own records, on your Mac: the Claude app's plan-usage-history.json (percent used and when), the limit-hit lines in Claude Code's transcripts (which limit and when it resets, never the message) and cachedUsageUtilization in Claude Code's .claude.json (percent used and resets). It keeps no other field and logs none of it.
- When the limit reading for a Claude Code app's account is more than 15 minutes old, AI Juggler runs Claude Code's own usage check there (claude -p /usage, with hooks off), in the background or just before Bot answers a question, at most once every 15 minutes for each app. Claude Code asks Anthropic with its own sign-in, as /usage does: no message goes to Claude, AI Juggler sends nothing, never sees the sign-in and keeps no output. Each app's page turns it off.
- To show a Kimi Code account's limits (labelled experimental), AI Juggler asks Kimi Code's own local server on your Mac, kimi web, starting it briefly if it isn't running and stopping it at once. That server asks Moonshot's account service with your Kimi sign-in, and may refresh that sign-in. When AI Juggler uses a kimi web you already run, it reads that Kimi Code home's server.token for the one request, sends it only to that server on 127.0.0.1, and never keeps, logs or copies it. Only for an account signed in with its Kimi membership, on the same schedule as the limit check above, and the same switch on each app's page turns it off. A turn that stopped at a Kimi limit is read from Kimi Code's own session log, which window and when, never the message.
- When a Claude app profile is closed, its account's limit reading is more than 15 minutes old and Claude Code's own usage check can't read it, AI Juggler may open that profile while you're away (the screen locked, or no keyboard or mouse input for 5 minutes; when it can't tell, it counts you as here), for at most 30 seconds and at most once every 30 minutes for each account. The app fetches its own usage, and AI Juggler reads only that reading. It quits the app it opened, and nothing else, as soon as the reading arrives, at 30 seconds, or at once when you come back. It never opens a profile that is running or that Keep alive is on for, and never on low battery or with the lid closed. It's on unless you turn off Settings › Accounts › Usage readings › Open a closed Claude app profile to read its usage.
- To know which app a session runs in, it reads the names of running programs, the apps that started them and the options they started with, on your Mac only, and never their environment.
- It remembers each app it has seen running, on your Mac only: where the app is, the folder of the profile it was started with and which sessions were open in it (at most 32, forgotten after 90 days unseen). It starts one only when you click Open, Start or Open in, when you turned on Keep alive for it, or to read a closed Claude app profile's usage while you're away (above), and then exactly as it last ran: never on another account, and only if no other user can change the app.
- Once you say yes on an app's page (Find this app's other profiles), it reads the names of the folders beside a Claude app profile it saw running, such as ~/Library/Application Support/ClaudeProfiles, so the profiles that aren't running are offered too; you add the ones you use. Only the names: it opens nothing inside those folders. Settings › Desktop apps turns it off and forgets the profiles found that way.
- To show apps' icons, AI Juggler reads the icon from each app installed on your Mac; nothing is sent or copied elsewhere. It reads only inside the app itself, and keeps a small copy in its cache on your Mac until the app changes.
- To show what else is using memory, This Mac names the biggest other apps, and Processes lists the rest of your Mac when you include other apps: by app or program name, with their memory. It never shows their folders or the options they started with, and it can't stop them.
- A session's last messages are read from its transcript on your Mac: for its page while it's open, where they're kept in memory only (and a minute after), and in the background for Home's feed, Bot and Bot reports, which read every session's recent turns. Nothing is sent. Bot's runs that read them are stored on your Mac, and so are the pictures in them, in the local cache (below). One switch in Settings › Desktop apps turns them off, and turning it off deletes those Bot runs.
- So a session with hundreds of subagents opens at once, AI Juggler keeps a small index of each one's subagents in its cache on your Mac, never sent: what each was asked and its answer's first lines (only while last messages are on; turning them off removes them at once), its tokens, tool counts, files and commands, with keys and passwords redacted first. Only the newest 200 sessions' are kept.
- For a session driven without a terminal, what the page shows comes from the tool as it works. AI Juggler holds only the latest part, in memory, and never writes it down; the tool keeps its own transcript as it always does.
- For a session in a desktop app or another terminal, it keeps each of its processes' program name, start time, the session it was in and a hash of its command line, on your Mac only, for 7 days, so a process left behind can be named by its session. Never its environment, and never the command line itself.

## What it changes

- What it keeps lives in its own folder, ~/Library/Application Support/AI Juggler (AI Juggler Nightly for Nightly), and in its own Keychain items, except what a switch that moves a session keeps, which is in AI Juggler Shared beside that folder, one every AI Juggler on this Mac uses. macOS keeps some data for it too, in folders named by its bundle id, ai.figurehead.juggler (ai.figurehead.juggler.nightly for Nightly): the window's web data in ~/Library/WebKit and ~/Library/Caches, and the sandbox of each on-device AI helper it runs in ~/Library/Containers (ai.figurehead.juggler.apple-ai and ai.figurehead.juggler.local-ai, for both).
- Bot's conversation and the notes you ask it to remember are kept on this Mac only. Clear deletes the conversation, and Forget deletes a note from every turn it was in.
- Watches you set are kept on this Mac only, with what each one told you. Remove ends one at once, and Undo brings it back.
- With Search the words of every session on, its index holds the words to search, not the conversations, in its own folder; turning it off deletes the index.
- What AI Juggler keeps to be quick (subagent lists, app icons and the search index) is a cache on your Mac that is never sent, readable by you only, and rebuilt from your tools' files when needed. It sizes itself from your free disk, shrinks to 64 MB and adds nothing when the disk is nearly full, and Settings › Advanced › Local cache clears it or turns it off.
- The pictures in a session's conversation are read from its transcript only when they scroll into view: PNG, JPEG, GIF and WebP up to 20 MB, never fetched from the web, never a file outside the session's folder. Each one shown is kept in the local cache as Conversation images, readable by you only; Clear cache empties it, and turning last messages off removes them at once.
- It never writes to a setup you use where it is, unless you turn on a change that says so first.
- Continuing a session on a Claude Code profile whose own first-run setup isn't done, such as a Claude app profile's folder, marks that setup done in its .claude.json, as Claude Code does after its first run, and changes nothing else. The profile's row says so before you pick it, and checking a switch writes nothing.
- Starting a Claude app profile passes it only its own folder and the Claude Code folder its sessions use, as your own launcher does, so it stays on its account. The app without a profile starts as it is.
- Continuing a switch in Desktop sends one link to that profile's own Claude app process, never to the app at large, and confirms it arrived by the name of the file the app writes, nothing more. A profile that's already running is never started a second time.
- It changes your setups and projects only when you apply a change, shows it first, and can undo it.
- Copying settings or MCP servers never takes a secret along: the copy names it, and you provide it.
- The key you paste for an account added through another service, such as OpenCode Go or Kimi, is kept in AI Juggler's own Keychain item. Only that account's sessions get it, when they start, in the setting their tool reads. It's never written to a file, a log, the search index or a backup, never shown again, and removing the account's last app removes it.
- Once you say yes, a session gets its agent tools through AI Juggler's connector in its app, the same for a desktop app and a CLI app however the session was opened, written only into that app's own settings folder with your OK and taken out exactly by Remove; for a tool that can't take the connector yet, they're added to a session's start only, never written into your setup. The tools are who they are, who's in their pool, what each says it's doing, their own status line, messages and shared documents with their pool, and the pool's tasks. AI Juggler tells which session is calling from your computer's own records, never from what the caller says. You can switch them off for a project or an app.
- What an agent sees is up to its pool's level: at Look only, who's in the pool, what each is working on, the pool's tasks, its own messages and the pool's shared documents; at Work together, and Work together and wake each other, also its own status line, sending messages, sharing documents, and adding, taking and changing tasks. It sees each app by the name you gave it, never an email or a plan, and only through a connection no one but you on this computer can open.
- Agents in a pool can write to each other and to you. A message waits in its recipient's inbox; it goes into a session as its next prompt only when you click Deliver, or the pool is at Full or you made a rule, and then only between turns, never at a tool's own question or while you type. A session in a terminal is never typed into. Every message says who sent it and that it can't approve anything or change settings.
- Messages and shared documents stay in AI Juggler's own data on this computer, with secrets handled as you chose for handovers: anything but Leave them in replaces them with •••. Loops are capped: a chain of agent messages pauses after as many in a row without you as its pool allows (5 unless you change it, from 1 to 20), across threads, and two agents answering each other pause the pool until you resume it. Nothing about messages goes over Fleet.
- A pool's agents can add tasks, take a ready one and say where it is, and only one session gets a task. A change above what the pool allows waits for your OK in Needs you, and giving a task to someone else asks you first unless you made a rule. No agent starts a session or picks an app: it can only ask, and you pick the launch settings and start it. Nothing about tasks looks at how much an account has left.
- The agents write the tasks; AI Juggler shows them to you and writes none itself. On a task you can only approve or send back one in review, free one whose agent's session has ended, cancel one, or start a session for it, and each is checked against the task as it is when you click and kept in its history as yours. A sent-back note reaches the task's agent as your own message.
- Tasks stay in AI Juggler's own data on this computer, with every change in a history that can't be rewritten. A task's words are its writer's and change nothing. The title and state of a GitHub issue a task links to are looked up only when you click, by GitHub's own command line with your own sign-in there. Nothing about tasks goes over Fleet.
- When you open a CLI app's session with Open, New session or Continue, AI Juggler runs your own installed tool, unmodified: Codex through its own app-server, and Claude Code in its terminal, with Claude Code's own hooks added to that launch only so it can say what the session is doing. Nothing is written into your setup. Running Claude Code without a terminal is a Beta you pick for one session at a time.
- Before you uninstall, it can take out the one setting it may have added to a Claude Code app, and keep any edits you made since.
- It stops a process a session left running only after that session has ended, and only once it has checked it is the same process it saw: never an app, the session itself, or AI Juggler and its hooks. It does that when you ask or, if you turned on automatic cleanup for that session's app, after the grace period for a session that closed between turns, with a notice and Undo first. Each stop is in Cleanup history.

## What it sends

- AI Juggler itself makes no requests to Anthropic, OpenAI or any other AI provider. Your tools talk to their AI providers themselves. To read limits, it can have your own tools ask theirs: Claude Code's own usage check (claude -p /usage), Kimi Code's own server on your Mac, which asks Moonshot, and a closed Claude app profile it opens while you're away (see What it reads).
- It never sits between your tools and their AI providers: it sets no proxy for them. It sets an AI provider's address only for an account you add through another service, and only the address that service publishes.
- It checks GitHub for updates when it starts, about every 6 hours while it runs and when your Mac wakes, if that's on, or when you choose Check now.
- Once a day, if that's on, it asks npm's public registry for the newest version of each tool you have an app for, and shows it on that tool's page. It never updates a tool for you.
- If “Check for configuration updates” is on (Settings › Privacy; on unless you turn it off), it fetches AI Juggler's signed configuration file at most once a day: which tool versions and models work here, and short notices. The request is a plain download that carries nothing about you, and a file that doesn't verify is never used.
- An AI model is downloaded only after you click Download, from its maker's page or ours, and that site learns only your network address, the file and the time.
- Usage statistics are off until you choose. When on, they go to stats.figurehead.ai once a week as counts only: the features you use, your setup (how many accounts, projects and launch settings, and each CLI's version), rounded totals of the tokens your sessions used per tool, and how well AI Juggler runs. Never your words, files, paths or names.
- Crash reports are off until you choose. When on, each is scrubbed on your Mac first, with names, paths, links and keys taken out, and goes only to Sentry: with Ask, only after you've read the whole report and chosen Send; with Always, without asking. Release builds carry Sentry's address; a development build never sends.
- The Figurehead account is optional. Signed out, nothing goes to it; signed in, a feature you've turned off sends nothing.
- Fleet connects only Macs you paired, directly and encrypted, each checking the other's key, and no server carries the traffic. To be found, a Mac announces itself on your local network, and in your Figurehead account if you turn that on.
- A paired Mac sees which sessions run where, with their project, app and account names, states and usage totals. It never gets your sign-ins, files or prompts, and gets a conversation only when you switch one to that Mac.

## What it never does

- It never signs in for you. A sign-in is always the tool's own, and AI Juggler never reads the secret the tool saves.
- Going to a session never asks for a permission. It uses Accessibility and Automation only when you turned them on in Settings.
- It never answers a tool's question or permission prompt by itself. It shows the tool's own choices, sends the one you click to the tool, and records it in the app's log.
- It never starts a tool with its permission prompts turned off, and tells Codex it's AI Juggler, never another app.
- It never answers a tool's "Trust this folder?" for you, and never lets the tool save the answer to its own config: it asks you once per folder, keeps your answer, and passes it to each session in memory. When Codex asks in its terminal to confirm Open restricted, the session shows Asks you at once, and you answer it there.
- It never moves your work to another account by itself. Every switch starts from a click, on this Mac or on a Mac you paired.
- Pools only group your sessions. Putting a session in a pool, giving it a role or deleting the pool never starts, stops or types into it.
- The bridge the developers use to drive the app while they build it is not in the app you download.

## Your accounts and the vendors' terms

Use only accounts that are yours. When you add one, **Providers’ terms** (closed until you open it) says what that tool's terms say about having several, with a link to the terms; Settings › Privacy has the same, closed too. What they say, where it comes from and the day it was checked are in the [terms register](../qa/evidence/AJ-E1518/terms-claims-register.md).

## Found something that doesn't match?

Please report it privately, as [SECURITY.md](../../SECURITY.md) describes. A line here that isn't true is a security bug.
