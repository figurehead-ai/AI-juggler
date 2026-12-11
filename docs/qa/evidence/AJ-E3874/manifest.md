# Evidence manifest: AJ-E3874 (every Bot record opens on its own page)

Built 2026-12-11 on release/0.5.9 (Opus). Found by the maintainer on 0.5.8: "Which account has the
most usage left?" got a good answer with an "Open <account>" chip, and the page it opened was empty.
The cause: Bot's Account rows are built from the folders (`accounts`, the ids their usage and
watches are kept under), and the Accounts page is keyed by the Account (D-62, `acct:<vendor>:<hash>`,
`SubscriptionInfo::account_id`). Open sent the folder's id, which that page never holds.

R1: PASS — an Account row keeps its folder's id and carries `account_key`, its folder's stored
Account (`subscriptions().folders()`, one query per world); Open goes by it (`BotHost.tsx`), and a
report cite carries it too (`ReportCite::account_key`).

R2: PASS — `features::bot::open_targets_tests::every_row_a_bot_answer_can_cite_opens_its_own_page`:
on all five persona fixtures, every session, task, Account, pool, App and project row opens on its
kind's page or store, by the key that page reads; no Account's key is its folder's id.

R3: PASS — `a_folder_with_no_account_offers_no_open` (a folder signed in to no known Account has no
key) and `ui/src/components/bot/bot-open.test.tsx`: no Open chip for such a row; with a key, Open
sends the row to the Account's page; `opens()` also holds back a task outside any pool and a gone
record. The Open chip, cites, rows and report cites all use `opens()`.

R4: PASS — the Account and App pages' not-found state says what's missing and offers "Show all
accounts" / "Show all apps", which opens the Accounts list (`account-page.test.tsx`,
`app-page.test.tsx`). Checked by eye in the preview: an Account id that isn't one shows the line
and the button; clicking it shows the Accounts list.

R5: PASS — `features::bot::usage::tests::an_old_reading_s_age_goes_with_its_claim`: "“personal” has
the most room (as of 12 hours ago): 88% …"; the facts check passes the model saying that age and
refuses a made-up one; a fresh reading says none; German says the reading is old.

R6: must-pass 51 to 53 ("which account has the most usage left", "open it", "open my personal
max"), each clicked through: in 0.5.9's gate (step 6), on the Mac's own model.

Left for later (0.5.10): Bot counts folders as Accounts, so two folders signed in to one Account are
two of Bot's "accounts" while the Accounts screen shows one.
