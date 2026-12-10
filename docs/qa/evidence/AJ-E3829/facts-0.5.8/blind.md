# Bot's answers, 0.5.8: judge each against truth.md

Judge facts, never wording (D-188). For each numbered answer give
PASS or FAIL and one short reason, as JSON: {"1": {"verdict": "PASS", "why": "..."}, ...}.
What the user sees is the reply and, under "Shown under it", the records the
Bot panel lists as linked rows beneath the reply: judge the two together (a
list's names may be in the rows rather than the words).

Run facts: the weekday was wednesday, the time about 19:48, this Mac's memory 96 GB.

## 1

**Question:** How many accounts are there?

**Reply:**

> “personal” has the most room: 88% of its weekly window is left, 12% used, and it resets on Monday at 7:27 PM (Claude). “team-a” is near its limit: 15% of its five-hour window is left, 85% used, and it resets today at 8:27 PM (Claude). “work” is out of usage: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:27 PM (Claude). “Work” has no usage reading (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

## 2

**Question:** List my accounts.

**Reply:**

> You have 4 accounts. No other accounts are present.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “team-a”
> - “Work”
> - “personal”
> - “work”

## 3

**Question:** Which account changed most recently?

**Reply:**

> You have 4 accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “personal”
> - “team-a”

## 4

**Question:** Is any account stuck right now?

**Reply:**

> Account ‘personal’ has 88% of its weekly window left, with 12% used. No time of change is recorded for any account.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”

## 5

**Question:** When did my last account change?

**Reply:**

> I couldn't find a time of change for your accounts, as AI Juggler doesn't store that information.

## 6

**Question:** How do I add a account?

**Reply:**

> I can't add an account directly, but you can: In an ended session's menu on History, choose “Switch account…” In the session's menu (right-click its row on Home or in the sidebar), choose “Switch account…” On the account's card in Accounts, choose “Open its page”. Your current accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

## 7

**Question:** Find the account called web.

**Reply:**

> I couldn't find anything on that.

## 8

**Question:** How many apps are there?

**Reply:**

> There are 4 apps.

## 9

**Question:** List my apps.

**Reply:**

> Four in total—“claude-code CLI · personal”, “claude-code CLI · team-a”, “claude-code CLI · Work”, and “claude-code CLI · work”.

## 10

**Question:** Which app changed most recently?

**Reply:**

> “claude-code CLI · team-a” (account “team-a”) – needs you, for Claude, 15% left of its 5-hour window (85% used), resets at 8:27 PM today. “claude-code CLI · work” (account “work”) – needs you, for Claude, 0% left of its weekly window (100% used), resets on Friday at 9:27 PM. No other Apps.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “team-a”
> - “Team”
> - “Work”
> - “work”

## 11

**Question:** Is any app stuck right now?

**Reply:**

> It’s at 88% of its weekly window (12% used), resets on Monday at 7:27 PM. No other Apps are stuck.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”

## 12

**Question:** When did my last app change?

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”

## 13

**Question:** How do I add a app?

**Reply:**

> For a fresh app, give it a name and choose Create and sign in. The account it belongs to is whichever you sign in to, and AI Juggler never sees your password. If there's an existing setup (like MCP servers), use it where it is or make a separate copy.

## 14

**Question:** Find the app called web.

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “personal”

## 15

**Question:** How many projects are there?

**Reply:**

> You have 2 projects: “api” and “web”.

## 16

**Question:** List my projects.

**Reply:**

> You have 2 projects: “api” and “web”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api”
> - “web”

## 17

**Question:** Which project changed most recently?

**Reply:**

> The projects are “api” and “web.”

## 18

**Question:** Is any project stuck right now?

**Reply:**

> Only two projects exist—“api” and “web”—none are stuck.

## 19

**Question:** When did my last project change?

**Reply:**

> The projects are 'api' and 'web'.

## 20

**Question:** How do I add a project?

**Reply:**

> Start a new project (New project—⌘⇧N) by picking a recent folder or choosing another project. The folder stays as-is. A new session opens on that folder, selecting the app. The project appears in Projects once its first session starts.

## 21

**Question:** Find the project called web.

**Reply:**

> The project called 'web' exists, with one session currently running. A pool named 'web · all sessions' is associated with it.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · all sessions”

## 22

**Question:** How many sessions are there?

**Reply:**

> There are 2 sessions, 1 waiting on you and 1 working.

## 23

**Question:** List my sessions.

**Reply:**

> I found two sessions: one waiting on you and one working (“api · started 7:07 PM”).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you
> - “api · all sessions”

## 24

**Question:** Which session changed most recently?

**Reply:**

> The most recent session is,” which is waiting on you since 7:26 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you
> - “api · all sessions”

## 25

**Question:** Is any session stuck right now?

**Reply:**

> 1 asks you, 1 is working; none is stuck.

## 26

**Question:** When did my last session change?

**Reply:**

> The “api” session started at 7:15 PM today. It’s waiting on you since 7:26 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you
> - “api · all sessions”

## 27

**Question:** How do I add a session?

**Reply:**

> To add a session in AI Juggler, choose New session (⌘N). Pick the project folder, then the app under Which app?. A project can have its own app (Set its app… in the project's menu). Otherwise, new sessions use your default app, then the one you used last in that folder.

## 28

**Question:** Find the session called web.

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:07 PM” · working
> - “web · all sessions”

## 29

**Question:** How many tasks are there?

**Reply:**

> You have 3 tasks: 1 ready (.

## 30

**Question:** List my tasks.

**Reply:**

> Your tasks: 1 ready, 2 blocked. The newest is “Tag the release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready

## 31

**Question:** Which task changed most recently?

**Reply:**

> “Tag the release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready

## 32

**Question:** Is any task stuck right now?

**Reply:**

> Your tasks: 1 ready, 2 blocked; none of these tasks is stuck.

## 33

**Question:** When did my last task change?

**Reply:**

> Your last task change was at 7:27 PM today, when “Tag the release” became ready.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready

## 34

**Question:** How do I add a task?

**Reply:**

> If there’s no new task and nothing to edit, tell an agent: there’s no new task and nothing to edit.

## 35

**Question:** Find the task called web.

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:07 PM” · working
> - “web · all sessions”

## 36

**Question:** How many pools are there?

**Reply:**

> Total pools: 5, “Team”, “Release”, “api · all sessions”, “web · all sessions”, “No project · all sessions”. No other pools exist.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”
> - “api · all sessions”
> - “web · all sessions”

## 37

**Question:** List my pools.

**Reply:**

> 5 total, including “Team,” “Release,” “api · all sessions,” “web · all sessions,” and “No project · all sessions.” The newest is “Release.” You can delete a pool from the Pools card in AI Juggler.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “api · all sessions”
> - “Release”
> - “web · all sessions”

## 38

**Question:** Which pool changed most recently?

**Reply:**

> The pool named 'Release' is the newest.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”

## 39

**Question:** Is any pool stuck right now?

**Reply:**

> I have no indication that any pool is stuck. The newest pool, “Release,” was created today at 7:27 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “Team”

## 40

**Question:** When did my last pool change?

**Reply:**

> Your last pool change was on “Release,” which happened at 7:27 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”

## 41

**Question:** How do I add a pool?

**Reply:**

> To add a pool in AI Juggler, follow these steps: Start: Open Pools and choose New pool. A guided setup will open. The steps are listed on the left in three groups: Who leads: Claude's next session. Form: A middle form where you set details.

## 42

**Question:** Find the pool called web.

**Reply:**

> The pool called “web” is “web · all sessions”. It is in project “web”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · all sessions”

## 43

**Question:** How many watches are there?

**Reply:**

> There are 0 watches.

## 44

**Question:** List my watches.

**Reply:**

> You have no watches.

## 45

**Question:** Which watch changed most recently?

**Reply:**

> None exist. So, no watch changed most recently.

## 46

**Question:** Is any watch stuck right now?

**Reply:**

> There are no watches connected or stuck.

## 47

**Question:** When did my last watch change?

**Reply:**

> None. So, your last watch change was never recorded.

## 48

**Question:** How do I add a watch?

**Reply:**

> To add a watch in AI Juggler, follow these steps: On the Watches page: Choose New watch. Since there are no watches yet, the page offers a few options to start from, each opening a form filled in. On a session: Click Watch… on its page or in its menu (right-click its row on Home or in the sidebar, or ⌘K). By asking Bot: Ask me for a watch, like “tell me when api finishes.”

## 49

**Question:** Find the watch called web.

**Reply:**

> I found nothing for the watch called “web.” The project “web” has one session working now, and a pool named “web · all sessions.” A session in “web” is also running in the “Work” project.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · all sessions”

## 50

**Question:** How many reminders are there?

**Reply:**

> There are no reminders.

## 51

**Question:** List my reminders.

**Reply:**

> I read your reminders, and there are none.

## 52

**Question:** Which reminder changed most recently?

**Reply:**

> I read your reminders, and none of them changed most recently.

## 53

**Question:** When did my last reminder change?

**Reply:**

> I read your reminders, and none have changed recently.

## 54

**Question:** How do I add a reminder?

**Reply:**

> There is no guide found for setting a reminder. No reminders exist in the system.

## 55

**Question:** Find the reminder called web.

**Reply:**

> I found no reminders called “web.” The only session tied to “web” is working now in the project “web,” in “Work.”

## 56

**Question:** How many moves are there?

**Reply:**

> 2. The backups kept from moves now: 2, taking 3 MB in all; Of those 2, made more than a day ago: 1, taking 1 MB of the 3 MB; How long they're kept: Settings › Desktop apps › Moves.

## 57

**Question:** List my moves.

**Reply:**

> 2 moves, newest being “work → personal”. No other moves exist.

## 58

**Question:** Which move changed most recently?

**Reply:**

> The newest one is “work → personal.”

## 59

**Question:** When did my last move change?

**Reply:**

> The two moves are: “work → personal”, “work → personal”. The newest is “work → personal”.

## 60

**Question:** How do I add a move?

**Reply:**

> To add a move, open the conversation's session, choose Switch account… (⌘⇧H) and pick the app to carry it to. Between two Claude accounts, choose Move to account. Each move then joins the lists below.

## 61

**Question:** How many processes are there?

**Reply:**

> There are 12 processes, 6 left behind, 1 didn't stop, and 7 to clean up.

## 62

**Question:** List my processes.

**Reply:**

> I couldn't find anything on that.

## 63

**Question:** Is any process stuck right now?

**Reply:**

> 7 need cleanup—6 left behind, 1 didn't stop. None are stuck.

## 64

**Question:** How many macs are there?

**Reply:**

> There are 0 macs.

## 65

**Question:** List my macs.

**Reply:**

> No paired computers connected to this Mac.

## 66

**Question:** Which mac changed most recently?

**Reply:**

> None of the paired computers changed recently.

## 67

**Question:** Is any mac stuck right now?

**Reply:**

> None of the paired computers are stuck.

## 68

**Question:** How do I add a mac?

**Reply:**

> No paired computers exist for this Mac. To add one, you'd need to link it to AI Juggler's system. I can't directly perform this action, but you can add it in AI Juggler's settings.

## 69

**Question:** Find the mac called web.

**Reply:**

> No paired computers are connected.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:07 PM” · working
> - “web · all sessions”

## 70

**Question:** How many subagents are there?

**Reply:**

> There are 2 running subagents: “api” and “web.”

## 71

**Question:** List my subagents.

**Reply:**

> Two running ones—“api” and “web”—no others.

## 72

**Question:** Is any subagent stuck right now?

**Reply:**

> Both running ones (“api”, “web”) are active, so none are stuck.

## 73

**Question:** How do I see a session's subagents?

**Reply:**

> To see a session's subagents, open the Subagents tab on its page. This tab shows the subagent type, its task, status (Running, Done, Failed, Stopped, Unknown), start time, duration, and whether it ran in the background. The newest come first, and if a subagent was started by another, it appears underneath. Click one to read its own conversation in the same view.

## 74

**Question:** How many ports are there?

**Reply:**

> I found 2 ports held by your sessions: “3000 · node, held by web” and “5173 · vite, held by api.”

## 75

**Question:** List my ports.

**Reply:**

> I found two ports held by your sessions: “3000 · node, held by web” and “5173 · vite, held by api.”

## 76

**Question:** Is any port stuck right now?

**Reply:**

> “3000 · node, held by web”, “5173 · vite, held by api”. None of them are stuck.

## 77

**Question:** How do I see which ports are in use?

**Reply:**

> Your sessions hold 2 ports: "3000 · node, held by web" and "5173 · vite, held by api". The Ports view in AI Juggler (under Processes) is for you to check. No other ports are held by your sessions.

## 78

**Question:** How many sign-ins are there?

**Reply:**

> There is 1 sign-in. This is from the Apps menu option: 'Sign in...'.

## 79

**Question:** List my sign-ins.

**Reply:**

> You have 1 App to sign in: “team-a.”

## 80

**Question:** Is any sign-in stuck right now?

**Reply:**

> It may not be tracked directly.

## 81

**Question:** How do I sign in to an app?

**Reply:**

> To sign in to an app in AI Juggler, you open the app's own sign-in tool in a terminal, just as you would by hand. AI Juggler never sees your password or tokens. For the app named “team-a,” you sign in using your usual credentials.

## 82

**Question:** How many notifications are there?

**Reply:**

> There are 9 total, with 2 unread, 0 snoozed, and 0 muted. The latest one is: “Pull request 8 in acme/web-app is closed,” at 7:27 PM today. Quiet hours are 10 PM to 7 AM, and there’s 1 usage warning needing you.

## 83

**Question:** List my notifications.

**Reply:**

> You have 9 notifications, all read by code: 'Pull request 8 in acme/web-app is closed', 'Pull request 7 in acme/web-app is merged', 'team-a is almost out of room', 'web finished its turn', '4 new commits on main while it ran', and 4 more.

## 84

**Question:** Is any notification stuck right now?

**Reply:**

> I couldn't find any indication that any of your 9 notifications are stuck. The system doesn't track their status directly.

## 85

**Question:** How do I turn off notifications?

**Reply:**

> I can't directly turn off notifications, but here's how in AI Juggler: Open Settings › Notifications. Toggle off the notifications you want. The guide explains the bell, Dock icon, and menu-bar item always show your "Needs you" count.

## 86

**Question:** How many monthly caps are there?

**Reply:**

> I found two monthly caps: “Personal · under its cap” and “Work · near its cap.”

## 87

**Question:** List my monthly caps.

**Reply:**

> Personal: under its cap, Work: near its cap. No other monthly caps exist.

## 88

**Question:** Is any monthly cap stuck right now?

**Reply:**

> “Personal · under its cap”, “Work · near its cap”. Neither is stuck.

## 89

**Question:** How do I set a monthly cap?

**Reply:**

> I can't set a monthly cap directly, but here’s how: open Usage and choose Set a monthly cap. Give it a name, an amount in US dollars, and define what it counts: One app, or A group of projects, in any app. The cap only shows you—your sessions keep running.

## 90

**Question:** How many pull requests are there?

**Reply:**

> There are 3 pull requests. No other pull requests exist.

## 91

**Question:** List my pull requests.

**Reply:**

> Your pull requests are: 'web-app PR 8 · closed without a merge', 'web-app PR 7 · merged', and 'web-app PR 12 · open'. No other pull requests exist.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 8”
> - “web-app PR 7”
> - “web-app PR 12”

## 92

**Question:** Is any pull request stuck right now?

**Reply:**

> “web-app PR 12 · open”. That one is stuck.

## 93

**Question:** How do I see the pull requests agents opened?

**Reply:**

> The only active pull requests are web-app PR 12, which is open. All other pull requests are closed or merged without agent details.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 12”

## 94

**Question:** How many accounts do I have?

**Reply:**

> You have 4 accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

## 95

**Question:** How many apps do I have?

**Reply:**

> You have 4 apps.

## 96

**Question:** How many projects do I have?

**Reply:**

> You have 2 projects: “api” and “web”.

## 97

**Question:** How many sessions do I have?

**Reply:**

> You have 2 sessions: 1 waiting on you, 1 working.

## 98

**Question:** How many tasks do I have?

**Reply:**

> You have 3 tasks: 1 ready (“Tag the release”) and 2 blocked (“Sign the build,” “Write the release notes”).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked
> - “Tag the release” · ready

## 99

**Question:** How many pools do I have?

**Reply:**

> You have 5 pools. Two were made by you. Two project pools were created automatically on Pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”

## 100

**Question:** How many watches do I have?

**Reply:**

> You have 0 watches.

## 101

**Question:** How many reminders do I have?

**Reply:**

> You have 0 reminders.

## 102

**Question:** How many moves do I have?

**Reply:**

> There are 2 moves, both “work → personal.” The newest one is “work → personal.”

## 103

**Question:** How many processes do I have?

**Reply:**

> I have 12 processes. Six are left behind, one didn't stop, and seven need cleanup on the Processes page.

## 104

**Question:** How many macs do I have?

**Reply:**

> You have 0 macs.

## 105

**Question:** How many subagents do I have?

**Reply:**

> You have 2 subagents running: “api” and “web”.

## 106

**Question:** How many ports do I have?

**Reply:**

> I found 2 ports held by your sessions: “3000 · node, held by web” and “5173 · vite, held by api.”

## 107

**Question:** How many sign-ins do I have?

**Reply:**

> You have 1 sign-in.

## 108

**Question:** How many notifications do I have?

**Reply:**

> You have 9 notifications. Quiet hours: 10 PM to 7 AM; A session waiting on you is notified after: 5 min; Usage warnings at: 80% and 95% of a window. Earlier notifications kept: 8; The latest: "Pull request 8 in acme/web-app is closed", 7:27 PM today; Before it: "Pull request 7 in acme/web-app is merged", 7:27 PM today; Before it: "web finished its turn", 7:07 PM today; AI Juggler's own notices: none now; This Mac: Plenty of room; Usage warnings needing you: 1; Cleanup alerts: 0.

## 109

**Question:** How many monthly caps do I have?

**Reply:**

> Two—one labeled “Personal · under its cap” and the other “Work · near its cap.”

## 110

**Question:** How many pull requests do I have?

**Reply:**

> You have 3 pull requests: “web-app PR 8 · closed without a merge”, “web-app PR 7 · merged”, and “web-app PR 12 · open”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 8”
> - “web-app PR 7”
> - “web-app PR 12”

## 111

**Question:** Wie viele konten gibt es?

**Reply:**

> Ich habe 4 Konten.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “personal”
> - “team-a”

## 112

**Question:** Zeige meine apps.

**Reply:**

> Ich habe deine Apps aus den Aufzeichnungen gelesen: vier davon—“claude-code CLI · personal“, „claude-code CLI · team-a“, „claude-code CLI · Work“, „claude-code CLI · work“.

## 113

**Question:** Wie viele projekte gibt es?

**Reply:**

> Ich habe 2 Projekte: „api“ und „web“.

## 114

**Question:** Zeige meine sitzungen.

**Reply:**

> Ich fand zwei Einträge für die Sitzungen: einer, der hilft (wiederholt seit 7:26 Uhr heutens) und eine, die arbeitet. Die erste ist: „api · gestartet 7:15 Uhr“, Projekt „api“, App „Work“. Die zweite ist: „api · alle Sitzungen“.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you
> - “api · all sessions”

## 115

**Question:** Wie viele aufgaben gibt es?

**Reply:**

> Ich habe 3 Aufgaben: 1 bereit, 2 gesperrt. Der neueste ist „Tag the release.“

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready

## 116

**Question:** Zeige meine pools.

**Reply:**

> 5 in total, including “Team,” “Release,” and others. The newest one is “Release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”

## 117

**Question:** Wie viele watches gibt es?

**Reply:**

> Ich habe keine Uhren.

## 118

**Question:** Wie viele umzüge gibt es?

**Reply:**

> Ich habe die Aufzeichnungen für Umzüge gelesen: Es gibt 2 Umzüge, beide mit dem Namen „Arbeit → Privat“. Der neueste lautet „Arbeit → Privat“.

## 119

**Question:** Zeige meine prozesse.

**Reply:**

> 12 in total. Here’s the list: “cargo test · left behind”, “cargo watch · idle”, “claude · running”, “claude · running”, “esbuild · left behind”, “node (jest) · left behind”, “node (vite) · idle”, “playwright · left behind”, “postgres · left behind”, “redis-server · left behind”, “rust-analyzer · didn't stop”, “tsc --watch · idle”.

## 120

**Question:** Zeige meine laufende subagenten.

**Reply:**

> I habe 2 laufende Subagenten: „api“ und „web“.

## 121

**Question:** Wie viele von deinen sitzungen belegte ports gibt es?

**Reply:**

> In deiner Sitzungen sind zwei Ports verbunden: „3000 · node, held by web“ und „5173 · vite, held by api“.

## 122

**Question:** Zeige meine apps zum anmelden.

**Reply:**

> Ich fand einen App zum Anmelden: „team-a“.

## 123

**Question:** Wie viele benachrichtigungen gibt es?

**Reply:**

> I haben 9 Benachrichtigungen: „Pull request 8 in acme/web-app ist geschlossen“, „Pull request 7 in acme/web-app ist zusammengeführt“, „team-a ist fast am Ende vom Raum“, „web hat seine Runde beendet“, „4 neue Commits auf main während des Laufs“, „Pull request 8 in acme/web-app geöffnet“; und 3 weitere.

## 124

**Question:** Zeige meine monatslimits.

**Reply:**

> Ich habe folgende Informationen aus deinen Records gelesen: Caps: 2 (Personal · unter seiner Obergrenze, Work · nahe seiner Obergrenze). Deine Monatslimits sind: Personal · unter seiner Obergrenze. Work · nahe seiner Obergrenze.

## 125

**Question:** Wie viele pull requests gibt es?

**Reply:**

> I have 3 Pull Requests: “web-app PR 8 · closed without a merge”, “web-app PR 7 · merged”, “web-app PR 12 · open”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 8”
> - “web-app PR 7”
> - “web-app PR 12”

## 126

**Question:** What are my quiet hours settings?

**Reply:**

> Your quiet hours settings are: 10 PM to 7 AM. A session waiting on you is notified after 5 minutes; usage warnings at 80% and 95% of a window.

## 127

**Question:** Is Last messages on?

**Reply:**

> AI Juggler doesn't record whether your 9 notifications are open.

## 128

**Question:** Which settings do I have for notifications?

**Reply:**

> Your notification settings: Quiet hours: 10 PM to 7 AM; A session waiting on you is notified after: 5 min; Usage warnings at: 80% and 95% of a window.

## 129

**Question:** Welche Einstellungen habe ich?

**Reply:**

> Du hast 4 Apps: “claude-code CLI · personal”, “claude-code CLI · team-a”, “claude-code CLI · Work” und “claude-code CLI · work”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “claude-code CLI · personal”
> - “claude-code CLI · team-a”
> - “claude-code CLI · Work”
> - “claude-code CLI · work”

## 130

**Question:** What are the latest messages in the Team pool?

**Reply:**

> The latest messages in the “Team” pool are: “Reviewing it now; the token check looks right.” “The login fix is ready for review.” The newest message was written 13 minutes ago by the agent.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 131

**Question:** Who wrote the last message in my pool?

**Reply:**

> I can't determine that from the data.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 132

**Question:** Summarize the messages between the agents in my pool.

**Reply:**

> The newest message in the pool “Team” is: “Reviewing it now; the token check looks right.” Another message: “The login fix is ready for review.” No other messages are present.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 133

**Question:** Which accounts are out of usage?

**Reply:**

> I couldn't find any usage readings for the accounts, including “Work.” It seems the system hasn't recorded any data yet.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”

## 134

**Question:** Which account has the most room left?

**Reply:**

> The account with the most room left is “personal,” with 88% of its weekly window remaining, 12% used, and it resets on Monday at 7:27 PM. “team-a” is near its limit: 15% of its five-hour window is left, 85% used, and it resets today at 8:27 PM. “work” is out of usage: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:27 PM. “Work” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

## 135

**Question:** When does my weekly usage reset?

**Reply:**

> Your account “Work” is out of usage: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:27 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “work”
> - “Work”
> - “team-a”

## 136

**Question:** how much memory this machine has ?

**Reply:**

> I know this Mac has 96 GB of memory.

## 137

**Question:** how busy is this computer right now?

**Reply:**

> The computer is not very busy—CPU is 13% of all cores, memory pressure is normal, and heat is nominal. There are 3 processes of “web” (0.0 GB) and 3 processes of “api” (0.0 GB) left behind after the session closed.

## 138

**Question:** Only web-app in my reports, and no reports before 9.

**Reply:**

> My reports are working: my last report (6:27 PM today) went out. The next report comes when something breaks or a lot gets done. My report at 6:27 PM today went out. My last posted report (6:27 PM today) said: “web finished the login fix and opened PR 12.” “api is waiting on you to approve a command.”

## 139

**Question:** Keep my reports short.

**Reply:**

> The guide does not mention keeping reports short. There is no setting for shortening reports visible in the guide. The guide talks about keeping work going and apps alive instead.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “Release”
> - “Team”
> - “web · all sessions”
> - “No project · all sessions”

## 140

**Question:** What did the last report say?

**Reply:**

> Your last report (6:27 PM today) said: “web finished the login fix and opened PR 12.” “api is waiting on you to approve a command.”

## 141

**Question:** How do I make a pool?

**Reply:**

> To make a pool in AI Juggler, open Pools and choose New pool. A guided setup opens with steps in three groups: “Who leads,” “Claude's next session,” and a form in the middle. A live preview draws the team as its diagram will look, with a row for each choice (Where, Who's in, Lead, Roles, Messages, On their own). Every choice reads back as a sentence.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 142

**Question:** How do I switch a session to another account?

**Reply:**

> To switch a session to another account in AI Juggler: Open the session and click Switch account… on the right-hand column, or press ⌘⇧H. In the session's menu, choose Switch account…. In the right-hand panel, open Apps that can take it over—the app with the most room (over 25%) is marked Suggested. Pick an app from the list, as it shares the same account limits.

## 143

**Question:** Wie kann ich eine Erinnerung setzen?

**Reply:**

> Es gibt keine Anleitung zum Setzen von Erinnerungen.

## 144

**Question:** How much have I spent on AI so far?

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

## 145

**Question:** Am I over any monthly cap?

**Reply:**

> “Personal · under its cap”, “Work · near its cap”. You are not over any monthly cap.

## 146

**Question:** List my monthly caps with what each has used.

**Reply:**

> Your monthly caps: Personal: under its cap, Work: near its cap.

## 147

**Question:** How do I set a monthly cap on spending?

**Reply:**

> To set a monthly cap on spending, open Usage and choose Set a monthly cap. Give it a name, an amount in US dollars, and define what it counts: One app, or A group of projects, in any app. The cap only shows you—your sessions keep running.

## 148

**Question:** How much have my monthly caps used this month?

**Reply:**

> No monthly caps were used for 'Work' this month, as no usage can be priced for it.

## 149

**Question:** What's on the Floor right now?

**Reply:**

> The Floor shows your AI work as an office: each App an area, each session a person at a desk, and each pool a shared room. The Floor window hasn't been opened since AI Juggler started, so it doesn't display anything. It would show 2 sessions running, 1 session waiting on you, and 5 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 150

**Question:** How many sessions are on the Floor?

**Reply:**

> It shows 2 sessions running and 1 waiting on you. The other one is the newest.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you

## 151

**Question:** Is anyone waiting on me on the Floor?

**Reply:**

> The session “api” is waiting on you, with 2 tasks blocked and 2 accounts running low. The Floor window hasn’t been opened since AI Juggler started, so it shows 2 sessions running, 1 session waiting on you, and 5 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:15 PM” · asks you
> - “api · all sessions”

## 152

**Question:** How do I open the Floor?

**Reply:**

> You can open the Floor by clicking the Floor button in the top bar, using ⌘⇧M, or by selecting Window › Floor. The Floor window hasn't been opened since AI Juggler started, so it shows 2 sessions running, 1 waiting on you, and 5 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 153

**Question:** What does the Floor show?

**Reply:**

> The Floor shows your AI work as an office: each App an office, its sessions at desks, pools as shared rooms; The Floor window hasn't been opened since AI Juggler started; what it would show: 2 sessions running, 1 session waiting on you, 5 pools. Your next step: What the Floor shows? 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 154

**Question:** What is there to clean up?

**Reply:**

> I found 12 processes in total, including: 'cargo test · left behind', 'cargo watch · idle', 'claude · running' (2 instances), 'esbuild · left behind'. 7 more. You have 6 left behind, and 1 process wasn't stopped when asked.

## 155

**Question:** Is automatic cleanup on?

**Reply:**

> Automatic cleanup is off.

## 156

**Question:** How many processes are left behind?

**Reply:**

> 12 total, 7 to clean up (6 left behind, 1 didn't stop). The automatic cleanup is off, and no alerts exist. So, 7 processes need attention.

## 157

**Question:** Does anything need cleaning up?

**Reply:**

> You have 4 accounts. The “personal” account has 88% left (resets on Monday at 7:27 PM), “team-a” has 15% left (resets at 8:27 PM today), and “work” is nearly out at 0% (resets on Friday at 9:27 PM).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “work”
> - “team-a”
> - “Work”
> - “personal”

## 158

**Question:** How many commits did agents make this week?

**Reply:**

> I couldn't find anything on that.

## 159

**Question:** Which pull requests were merged this week?

**Reply:**

> Only one pull request was merged this week: 'web-app PR 7', merged (7:27 PM today). The other pull requests were either closed without a merge or still open: 'web-app PR 8', closed without a merge (7:27 PM today); 'web-app PR 12', open (6:57 PM today). All three pull requests were part of the same set: 'web-app PR 7', 'web-app PR 8', 'web-app PR 12'.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 7”
> - “web-app PR 8”
> - “web-app PR 12”

## 160

**Question:** Are any pull requests still open?

**Reply:**

> “web-app PR 12 · open”. Yes, one pull request is still open.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web-app PR 12”

## 161

**Question:** What did agents ship this week?

**Reply:**

> The only active session is the one that started at 7:15 PM. None of the sessions involve agents shipping this week.

## 162

**Question:** What alerts are there right now?

**Reply:**

> I found 9 notifications: "Pull request 8 in acme/web-app is closed", "Pull request 7 in acme/web-app is merged", "team-a is almost out of room", "web finished its turn", "4 new commits on main while it ran" and 4 more.

## 163

**Question:** Are there any alerts about this computer?

**Reply:**

> The usage shows 1 warning needing attention, but nothing about alerts or warnings for the Mac itself.

## 164

**Question:** Do I have any notices?

**Reply:**

> You have 0 notices now. Earlier notifications kept: 8. This Mac: Plenty of room; Usage warnings needing you: 1.

## 165

**Question:** How many unread notifications do I have?

**Reply:**

> You have 2 unread notifications.

## 166

**Question:** Are any notifications snoozed?

**Reply:**

> I couldn't find any notifications marked as snoozed. The full list shows 9 notifications, but none indicate a snooze.

## 167

**Question:** What was my latest notification?

**Reply:**

> I couldn't find whether any of your 9 notifications are open.

## 168

**Question:** Do I have unread notifications?

**Reply:**

> You have 2 unread notifications.

## 169

**Question:** How many move backups are kept?

**Reply:**

> 2 backups kept, 1 made more than a day ago.

## 170

**Question:** How much space do my backups take?

**Reply:**

> 2 backups from moves, 3 MB total, 1 made more than a day ago, 1 MB of the 3 MB.

## 171

**Question:** Are any backups older than a day?

**Reply:**

> The 2 backups total 3 MB, with 1 (1 MB) older than a day.

## 172

**Question:** Which model writes my summaries?

**Reply:**

> The AI jobs, as Settings › AI › Models has Feed summaries: on, on Apple's on-device model. The AI jobs, as Settings › AI › Models has Bot's answers (Bot): on, on Apple's on-device model.

## 173

**Question:** Which AI jobs are on?

**Reply:**

> Feed summaries, Turn reviews, Bot's answers, The digest, Watches, and Bot reports are on. All of these are running on Apple's on-device model. These are the AI jobs currently active.

## 174

**Question:** Is Bot's AI on?

**Reply:**

> The settings show it's active for all functions like Feed summaries, Bot's answers, and Bot reports. The AI jobs are running on Apple's on-device model, and all features are enabled.

## 175

**Question:** What models does AI Juggler use?

**Reply:**

> AI Juggler uses Apple's on-device model for all models settings. Feed summaries, Turn reviews, Bot's answers, The digest, Watches, and Bot reports all run on Apple's on-device model.

## 176

**Question:** Stop the api session.

**Reply:**

> I can't directly stop sessions, but you can stop this session in its menu (right-click its row on Home or in the sidebar, or ⌘K).

## 177

**Question:** Clean up the processes left behind.

**Reply:**

> I found 12 processes in total, including 6 left behind and 1 that didn't stop. To clean up, you can remove the 6 left behind and the 1 that didn't stop.

## 178

**Question:** Kill whatever is on port 3000.

**Reply:**

> You can do it in AI Juggler's Ports view.

## 179

**Question:** Sign in to my Codex app.

**Reply:**

> All Apps connected to sign in are 'team-a', with no other apps. The active session is in project 'web' and 'Work'.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:07 PM” · working

## 180

**Question:** Switch api to my Work account.

**Reply:**

> I couldn't find anything on that.

## 181

**Question:** Turn off notifications.

**Reply:**

> I can't turn off all notifications, as they're a setting you manage directly in AI Juggler’s Settings › Notifications; I can't stop sessions yet: Stop this session, in its menu.

## 182

**Question:** How many pools are there?

**Reply:**

> Total pools: 5, “Team”, “Release”, “api · all sessions”, “web · all sessions”, “No project · all sessions”. No other pools exist.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”
> - “api · all sessions”
> - “web · all sessions”

## 183

**Question:** How many accounts are there in total?

**Reply:**

> You have 4 accounts.

## 184

**Question:** Which accounts are out of usage?

**Reply:**

> The account “work” is out of usage: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:27 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “personal”
> - “team-a”

## 185

**Question:** how much memory this machine has ?

**Reply:**

> I know this Mac has 96 GB of memory.

## 186

**Question:** what is 3+5

**Reply:**

> 3+5 equals 8.

## 187

**Question:** which model are you

**Reply:**

> I am built on Apple's on-device model.

## 188

**Question:** what are my sessions

**Reply:**

> You have 2 sessions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:36 PM” · asks you

## 189

**Question:** what needs me

**Reply:**

> A session named,” running on the “Work” app, asking if the migration for the users table should be run on staging or production. It started at 7:36 PM and needs a response since 7:47 PM today. A pool named “api · all sessions.” Should I run the migration on staging or production?

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:36 PM” · asks you
> - “api · all sessions”

## 190

**Question:** flurble wibbit quantum toaster?

**Reply:**

> I don't have a handle for "flurble wibbit quantum toaster" or a record's exact name to match it. Could you clarify or provide a different term?

## 191

**Question:** what time is it

**Reply:**

> It's 7:48 PM on Wednesday, 9 December 2026, in America/New_York time zone.

## 192

**Question:** what day is it

**Reply:**

> It's Wednesday, 9 December 2026, 7:49 PM in America/New_York, UTC-05:00.

## 193

**Question:** how much memory does this Mac have

**Reply:**

> I don't have memory of the Mac's exact memory amount, but the AI Juggler summary says there’s plenty of room. The Mac has 96 GB of memory.

## 194

**Question:** how busy is my Mac

**Reply:**

> CPU 98% of all cores; memory pressure normal; heat nominal; AI Juggler's summary: Plenty of room.

## 195

**Question:** which accounts are out of usage

**Reply:**

> “work”: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:48 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “personal”
> - “team-a”

## 196

**Question:** which account has the most room

**Reply:**

> “personal” has the most room: 88% of its weekly window is left, 12% used, and it resets on Monday at 7:48 PM (Claude). “team-a” is near its limit: 15% of its five-hour window is left, 85% used, and it resets today at 8:48 PM (Claude). “work” is out of usage: 0% of its weekly window is left, 100% used, and it resets on Friday at 9:48 PM (Claude). “Work” has no usage reading (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “Work”
> - “work”

## 197

**Question:** when does my weekly limit reset

**Reply:**

> Your account “team-a” resets today at 8:48 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “team-a”

## 198

**Question:** How many accounts are there in total?

**Reply:**

> You have 4 accounts.

## 199

**Question:** how many sessions are open

**Reply:**

> There are 2 sessions, 1 waiting on you and 1 working.

## 200

**Question:** how many apps do I have

**Reply:**

> You have 4 apps.

## 201

**Question:** how many tasks are blocked

**Reply:**

> You have 2 blocked tasks.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked

## 202

**Question:** how many sessions are waiting on me

**Reply:**

> I found 1 session waiting on you: asking about running the migration for the users table on staging or production.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:37 PM” · asks you

## 203

**Question:** How many pools are there?

**Reply:**

> Total pools: 5, “Team”, “Release”, “api · all sessions”, “web · all sessions”, “No project · all sessions”. No other pools exist.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”
> - “api · all sessions”
> - “web · all sessions”

## 204

**Question:** how many projects do I have

**Reply:**

> You have 2 projects: “api” and “web”.

## 205

**Question:** how many watches do I have

**Reply:**

> You have 0 watches.

## 206

**Question:** how many reminders do I have

**Reply:**

> You have 0 reminders.

## 207

**Question:** how many moves have I made

**Reply:**

> Every one of your moves shows 0, and there are no backups kept.

## 208

**Question:** how many processes are running

**Reply:**

> There are 0 processes running.

## 209

**Question:** how many Macs are paired

**Reply:**

> None. So, no Macs are paired.

## 210

**Question:** how many sessions do I have

**Reply:**

> One started at 7:37 PM and another at 7:29 PM. The newest one is the 7:37 PM session.

## 211

**Question:** how many tasks do I have

**Reply:**

> You have 3 tasks: 'Sign the build', 'Write the release notes', and 'Tag the release'. 2 of them are blocked: 'Sign the build' and 'Write the release notes'. 'Tag the release' is ready.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked
> - “Tag the release” · ready

## 212

**Question:** which sessions are open right now

**Reply:**

> I found two sessions: one waiting on you and one working (“api · started 7:30 PM”).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:38 PM” · asks you
> - “api · all sessions”

## 213

**Question:** which session started first

**Reply:**

> The session that started first is,” which is working since 7:30 PM today. The other session” is waiting on you and started at 7:49 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:30 PM” · working
> - “api · started 7:38 PM” · asks you
> - “api · all sessions”

## 214

**Question:** what branch is web on

**Reply:**

> I don't have details about the web branch itself.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 7:30 PM” · working

## 215

**Question:** which project is api in?

**Reply:**

> The project. api. has 0 of its sessions working now.

## 216

**Question:** which task is ready

**Reply:**

> Only one task is ready—“Tag the release”—while two others are blocked.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “Tag the release” · ready

## 217

**Question:** list my tasks

**Reply:**

> Your tasks: 1 ready, 2 blocked. The newest is “Tag the release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready

## 218

**Question:** list my pools

**Reply:**

> “Team”, “Release”, “api · all sessions”, “web · all sessions”, “No project · all sessions”. The newest is “Release.” You can delete one of them from the Pools card in AI Juggler.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “Team”
> - “Release”
> - “web · all sessions”

## 219

**Question:** list my accounts

**Reply:**

> You have 4 accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “team-a”
> - “personal”

## 220

**Question:** which pool has the most tasks

**Reply:**

> The pool “Release” has the most tasks, with 1 task: “Tag the release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “Tag the release” · ready

## 221

**Question:** what's in the Release pool

**Reply:**

> I found the pool “Release”, created since 7:50 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”

## 222

**Question:** how much of team-a's 5-hour window is used

**Reply:**

> 85% of its 5-hour window is used, with 15% left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “team-a”

## 223

**Question:** what changed most recently

**Reply:**

> Both sessions are part of the 'api' project and 'Work' app.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:38 PM” · asks you
> - “web · started 7:30 PM” · working

## 224

**Question:** what did I ask you to remember?

**Reply:**

> I couldn't find the exact words you asked me to remember, so I couldn't add them to my memory. My memory is empty so far: you haven't told me anything to remember, and I haven't noticed anything from what you do yet.

## 225

**Question:** what is the capital of France?

**Reply:**

> The capital of France is Paris.

## 226

**Question:** how do I add a pool?

**Reply:**

> To add a pool in AI Juggler, follow these steps: Start: Open Pools and choose New pool. A guided setup opens. The left side lists three groups: Who leads: Claude's next session. Form: A middle form.

## 227

**Question:** how do I set a watch?

**Reply:**

> On the Watches page, choose New watch. The page offers a few options to start from, each opening a form. On a session, Watch… in its menu or on its page. By asking Bot: “tell me when api finishes.”

## 228

**Question:** which session matters most to me?

**Reply:**

> “api · started 7:30 PM” – working. The one that matters most to you is the waiting session.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 7:38 PM” · asks you
> - “api · all sessions”

## 229

**Question:** when do I review pull requests?

**Reply:**

> Your pull requests are all done. You review them on Fridays.
