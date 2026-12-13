# NA1 Back after a night away: Home and the Reports view after five or more Bot reports — walk sheet

Generated from `docs/qa/scenarios/` by `scripts/qa/scenario.py sheet NA1`: the steps and expectations are the automation's own.

- **Validates:** D-175, D-196
- **Exercises:** Bot's reports never rolled into the away digest (AJ-E3870), per-project briefings on Home (AJ-E3878), every lens and the Reports view after a night away
- **Runs on:** lab; layers L4
- **Build:** _(version and commit walked)_ · **Walked by / on:** _(who, date)_

Pass: every step does what it promised; nothing under 4; feedback ≤ 100 ms; nothing cut off or overlapping. A failure is a finding on its task, and the whole scenario is walked again from the start.

| # | Do | Expect | Seen | ms (feedback / done) | Works | Speed | Clarity | Layout | Captures (light · dark) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | After setup, open AI Juggler Dev on the lab (just night-away does both) and go to Home, light appearance first | Home opens on All; "While you were away" names the last look 11 hours ago; above it nothing, or only what came since you opened _(measure: Home's first paint ≤ 1 s)_ |  |  |  |  |  |  |  |
| 2 | All lens: read every card from the top down to the divider and below it; screenshot | Every Bot report posted overnight is its own card, newest first, each once; the digest under the divider holds the session endings and needs, never a Bot report and never "more updates" standing for reports; no row reads "Something changed." or another generic phrase |  |  |  |  |  |  |  |
| 3 | Bot reports lens; screenshot (lens not walked on the lab: first-run priming not run, so Bot has no engine there and the lens is hidden by design, D-144; walked on the installed Nightly, Beta gate 12) | Only Bot reports, newest first, each once, five or more since the last look; no divider and no digest on this lens |  |  |  |  |  |  |  |
| 4 | Open the newest report's card | Briefed by the model: one group per project, each with its verdict and a progress sentence naming its sessions as written; a decision for each session that waits on you, saying what it asks; the group whose agent answered its note says what is left (the gallery's captions) as its agent's; numbers only from measured progress |  |  |  |  |  |  |  |
| 5 | Open the third report of the night (posted in code's own lines, no model named) | Each project's lines read as plain sentences naming its sessions as written, with what finished, failed or waits on you; nothing generic, nothing claimed a model wrote |  |  |  |  |  |  |  |
| 6 | Needs you lens; screenshot | The two sessions waiting on you (shop on Claude Code, invoice-cli on Codex), each once, with its question; nothing that doesn't wait on you |  |  |  |  |  |  |  |
| 7 | Sessions lens; screenshot | The night's sessions in the Desktop profiles and the CLI apps alike, by their own titles; the personal profile's at its limit; the endings as Finished, the error as Failed; the blog session's switch from Claude Code to Codex once, as made just before you came back |  |  |  |  |  |  |  |
| 8 | Bot › Reports view; screenshot (lens not walked on the lab: first-run priming not run, so Bot has no engine there and the view is hidden by design, D-144; walked on the installed Nightly, Beta gate 12) | The same reports as the Bot reports lens, in the same order, each once; none missing, none doubled |  |  |  |  |  |  |  |
| 9 | Switch to dark appearance and take the five screenshots again | The same content; text and marks readable in dark |  |  |  |  |  |  |  |
| 10 | Check every screenshot by eye against the fail list | No report missing or shown twice; no row in generic words ("Something changed."); no digest on the Bot reports lens; no report out of order. Any one of these fails the release |  |  |  |  |  |  |  |

## Findings

_(each with its task, fix commit and the re-walk's date)_
