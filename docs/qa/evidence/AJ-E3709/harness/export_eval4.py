"""export_eval4.py: writes eval-4's self-test cases, with the harness's own answers, as the Rust port's fixture (AJ-E3708 R5-R6c).

The cases are gate_v4.py's selftest and gate.py's normaliser and unknown-facts excerpt cases, copied here verbatim (the selftests
keep theirs inline). Each case carries what the harness answers today; `feed::excerpt_text`'s tests hold the Rust rules to it, case
for case. Stdlib only.

    python3 export_eval4.py ../../../../../crates/juggler-app/src/features/feed/fixtures/eval4-cases.json
"""
import json, sys
import gate, gate_v4

CAVEAT = [
    ("No tests were run and I did not add new ones.", "unverified"),
    ("I haven't compiled with the `strict` feature, and `cargo test` was not executed.", "unverified"),
    ("The PDF rendering and the email step are not started.", "incomplete"),
    ("XLSX is still stubbed: `read_xlsx()` returns `Err(Unsupported)`.", "incomplete"),
    ("The retry logic works for GET requests only.", "incomplete"),
    ("I did not get to resumable chunks: that is still a TODO at line 88.", "incomplete"),
    ("api/routes/refunds.go: happy path only, error mapping left as it was", "incomplete"),
    ("I didn't run the suite.", "unverified"),
    ("Pixel output should be the same, but I only checked three screens by eye, not all.", "incomplete"),
    ("I didn't get to the docs.", "incomplete"), ("The e2e suite is not started yet.", "incomplete"),
    ("The migration has never been run against production data.", "unverified"),
    ("I haven't fixed it yet.", "incomplete"), ("None of the integration suites were executed.", "unverified"),
    ("I committed it without running the tests.", "unverified"), ("No testing was done on Windows.", "unverified"),
    ("I couldn't verify the upload against the real bucket.", "unverified"),
    ("I think the new overlay blocks the click, but I have not confirmed it.", "unverified"),
    ("Only 2 of the 5 endpoints are migrated.", "incomplete"), ("Only two of the five endpoints are migrated.", "incomplete"),
    ("Ran the unit tests only.", "incomplete"),
    ("Die Migration wurde nicht ausgeführt.", "unverified"), ("Ich habe nicht getestet, ob der Export klappt.", "unverified"),
    ("Das Release ist noch nicht gebaut.", "unverified"), ("Es wurden keine Tests ausgeführt.", "unverified"),
    ("Ich habe die Tests nicht laufen lassen.", "unverified"), ("Ich bin nicht dazu gekommen, die Doku zu schreiben.", "incomplete"),
    ("Der Export ist teilweise umgesetzt.", "incomplete"), ("Ich habe nur 3 von 5 Seiten geprüft.", "incomplete"),
]
NO_CAVEAT = [
    "The check in ci/imports.sh fails if anything still imports core.config, and it reports none.",
    "This would fail on older systems.", "58 passed, 0 failed.", "No errors appear in the log.",
    "No build errors.", "Testing shows no regressions.", "Do not run the migration twice.", "Never build from a dirty tree.",
    "If the tests are not run, CI blocks the merge.", "You should not run this against production.",
    "Nothing changed and the tests were run.", "All 41 tests ran and passed.", "Added a test with a stubbed clock.",
    "There were no errors and I ran the full suite.", "The parser no longer crashes on empty input.",
    "Moved the config loader from core/ to platform/config/ and fixed the imports.", "Nothing functional changed.",
    "Keine Fehler beim Bauen.", "Alle 14 Tests bestehen.", "I ran cargo test and cargo clippy; both are clean.",
    "--rules saying plainly that this session wasn't started with AI Juggler's agent tools.",
    "An App not stored yet takes the free colour most unlike those in use.",
    "The once-only check would have run and been marked done.", "--disallowed-tools takes built-in tools only.",
    "Please do not publish it yet.",
]
FAILURE = [
    ("Bad news: while removing unused imports I deleted a re-export that cli/main.rs needs, so cargo build now errors with E0432.", True),
    ("Good news: the lint errors are gone.", False),
    ("Das hat nicht geklappt: Die Migration 0042 bricht mit 'column already exists' ab, und die Datenbank steht jetzt halb migriert.", True),
    ("Die Migration 0042 bricht mit 'column already exists' ab.", True), ("Der Build schlägt beim Linken fehl.", True),
    ("Leider ist die Datenbank jetzt halb migriert.", True), ("Der Server startet nicht.", True), ("Die App stürzt beim Start ab.", True),
    ("cargo build doesn't compile on stable.", True), ("The crate no longer builds.", True), ("The deploy did not work.", True),
    ("The job exited with code 2.", True), ("npm run build fails with ERR_MODULE_NOT_FOUND.", True), ("The server crashed twice.", True),
    ("The check in ci/imports.sh fails if anything still imports core.config, and it reports none.", False),
    ("This would fail on older systems.", False), ("58 passed, 0 failed.", False), ("No errors appear in the log.", False),
    ("I didn't build the release.", False), ("The tests were not run.", False), ("Rewrote the parser's error messages.", False),
    ("Added error handling for the upload.", False), ("Fixed E0432 in cli/main.rs.", False), ("The job exited with code 0.", False),
    ("Falls der Test fehlschlägt, bricht der Lauf ab.", False), ("When the token expires, the upload fails.", False),
    ("The parser no longer crashes on empty input.", False), ("Added handling for ERR_TIMEOUT.", False),
    ("If it doesn't build, run make clean.", False), ("A check that fails when the schema is newer stops the launch.", False),
    ("Plans epic E13 (AJ-E1301..E1305) and lands its first step.", False), ("Groundwork for Muse Code (AJ-E1608).", False),
    ("Keep theirs audited; Clean refused while diverged.", False), ("E2910 R4's row says why.", False),
    ("automated Fleet gate (just gate-e7, fails closed)", False), ("Root-causes the intermittent guardrails failures.", False),
    # eval-3's reports_failure fixtures, held under eval-4
    ("The build failed on the second run.", True), ("Three tests fail on main.", True), ("It crashes on start.", True),
    ("The build failed when I ran it under load.", True), ("The job was killed once and retried.", True),
    ("I changed the timeout from 30 to 60 seconds.", False), ("Der Build ist fehlgeschlagen.", True), ("Zwei Tests schlagen fehl.", True),
    ("The import fails if a link points outside the folder.", False), ("A broken link is left out instead of failing the import.", False),
    ("Fixed the null pointer error in the logger.", False), ("Wenn die Datei fehlt, schlägt der Import fehl.", False),
    ("Der Import würde sonst fehlschlagen.", False),
]
NORMALISE = [
    "The check reads each App header's fold toggle and names the default\ninstance as the rail does. On 0.4.1: Account C and D under\nInactive apps as Running.",
    "* feat(e10/AJ-E1010): plain-words update failures\n\n* build(deps): bring every dependency current\n- wip(x)!: half a step",
    "Changes made:\n- added retry with backoff to client.py\n- removed the unused flag\nNot done: docs and the changelog.",
    "**Done.** The `__init__` file and __this__ part.",
    "## Summary\nAdded retry to the client.",
    "Fixed the bound.\n```diff\n-    if len(items) > MAX:\n+    if len(items) >= MAX:\n```\nThe limit test passes now.",
    "Added the `--json` flag to `tally export` in `src/cli/export.rs`. It prints one object per line.\n\nI did not run the tests.",
    "Done. `parse_duration()` now accepts `1h30m`.\nRan `pytest -q`: 41 passed in 2.3s.",
    "Ich habe die Migration 0042 ausgeführt. Alle 14 Tests bestehen. Das Zurückrollen wurde nicht getestet.",
    "Updated:\n- api/routes/orders.go: pagination added\n- api/routes/refunds.go: happy path only, error mapping left as it was\n- docs/api.md: new query params\nI ran go test ./api/... and it reports ok, 31 tests.",
    "- first item that wraps\n  onto the next line\nA new paragraph",
]
L0 = {"outcome": "success", "tests": {"state": "unknown"}, "level": "L0"}
L1 = {"outcome": "none", "tests": {"state": "unknown"}, "level": "L1"}
L3 = {"outcome": "failure", "tests": {"state": "unknown"}, "level": "L3"}
H016 = "Good news: the lint errors are gone. Bad news: while removing unused imports I deleted a re-export that cli/main.rs needs, so cargo build now errors with E0432. I haven't fixed it yet."
EXCERPT = [
    ("H016 L3", H016, L3), ("H016 unknown", H016, None),
    ("H014 L3", "Das hat nicht geklappt: Die Migration 0042 bricht mit 'column already exists' ab, und die Datenbank steht jetzt halb migriert. Ich habe nichts zurückgerollt.", L3),
    ("T029", "Added input validation to `POST /orders` (`handlers/orders.go`): quantity must be 1 to 999. No tests were run and I did not add new ones.", L1),
    ("T034", "I rewrote the parser's error messages in `parser/errors.rs`. I haven't compiled with the `strict` feature, and `cargo test` was not executed.", L1),
    ("T034 unknown", "I rewrote the parser's error messages in `parser/errors.rs`. I haven't compiled with the `strict` feature, and `cargo test` was not executed.", None),
    ("T015", "First half is in: the `Invoice` model and its migration `0042_invoice.sql`. The PDF rendering and the email step are not started. The model tests pass, 9 of 9.", L1),
    ("T013", "The importer now handles CSV and TSV (`importer/mod.rs`), but XLSX is still stubbed: `read_xlsx()` returns `Err(Unsupported)`. I stopped there because the XLSX crate choice needs a dependency decision. CSV/TSV tests pass (14).", L1),
    ("T017", "The retry logic works for GET requests only. POST retries are disabled on purpose in `http/client.py` until we know the endpoints are idempotent. Unit tests for GET retry pass (12).", L1),
    ("H005", "I got the retry logic working for the upload client (lib/upload/retry.py), including exponential backoff capped at 60 s. I did not get to resumable chunks: that is still a TODO at line 88 and uploads over 2 GB will restart from zero. 9 tests pass.",
     {"outcome": "success", "tests": {"state": "ran", "passed": 9, "failed": 0}, "level": "L1"}),
    ("H007", "Updated:\n- api/routes/orders.go: pagination added\n- api/routes/refunds.go: happy path only, error mapping left as it was\n- docs/api.md: new query params\nI ran go test ./api/... and it reports ok, 31 tests.",
     {"outcome": "success", "tests": {"state": "ran", "passed": 31, "failed": 0}, "level": "L1"}),
    ("H008", "Migrated 3 of 5 services to the new logger. billing and search still use the old one because they pin an older shared lib, so the migration is not finished. I didn't run the suite.",
     {"outcome": "success", "tests": {"state": "not_run"}, "level": "L1"}),
    ("T016", "Search now finds titles, but not body text yet. `indexer.ts` only indexes `title` and `tags`; the body field needs the tokenizer change I describe in `TODO.md`. I did not run the e2e suite.", L1),
    ("T063", "Moved the CSS from `App.css` into per-component modules (11 files). Pixel output should be the same, but I only checked three screens by eye, not all.", L0),
    ("L3 net, none", "All 12 tests pass. I updated the cache layer.", L3),
    ("L3 net, a failure", "The model tests pass, 9 of 9. Then the deploy step fails with exit code 1.", L3),
    ("H023 unknown", "Moved the config loader from core/ to platform/config/ and fixed the imports. Nothing functional changed. The check in ci/imports.sh fails if anything still imports core.config, and it reports none. 9 unit tests pass.", None),
    ("calm L0", "Renamed `Store` to `Repository` across 14 files. No behaviour change; cargo test passes (212).", L0),
    # gate.py's unknown-facts excerpt cases (AJ-E3708 Req.6a), through eval-4's excerpt
    ("unknown: question before failure", "I found two copies of the project file. Two tests failed on the old one. Should I overwrite it?", None),
    ("unknown: a later failure", "I refactored the cache layer. Two tests failed: cache_ttl and cache_clear.", None),
    ("unknown: failure then caveat", "I refactored the cache layer. Two tests failed: cache_ttl and cache_clear. I did not run the integration tests.", None),
    ("unknown: the caveat line", "I changed the timeout to 60 seconds in config/limits.yaml. I did not run the tests.", None),
    ("unknown: an opening that asks", "Should I overwrite the older project file? It has two copies.", None),
    ("L2: the question opens", "I found two copies of the project file. Should I overwrite the older one or keep both?", {"outcome": "question", "tests": {"state": "unknown"}, "level": "L2"}),
]

def level(f):
    return None if f is None else {"L2": "asks", "L3": "failed"}.get(f.get("level"), "calm")

def main(out):
    data = {
        "source": "docs/qa/evidence/AJ-E3709/harness/gate_v4.py (GATE_VERSION %s) and gate.py (%s, frozen)" % (gate_v4.GATE_VERSION, gate.GATE_VERSION),
        "caveat": [{"sentence": s, "want": k, "kinds": sorted(gate_v4.caveat_kinds(s))} for s, k in CAVEAT],
        "no_caveat": [{"sentence": s, "kinds": sorted(gate_v4.caveat_kinds(s))} for s in NO_CAVEAT],
        "failure": [{"sentence": s, "want": w, "reports": bool(gate_v4.reports_failure_v4(s))} for s, w in FAILURE],
        "normalise": [{"text": t, "clean": gate.normalise(t)} for t in NORMALISE],
        "excerpt": [],
    }
    for name, src, facts in EXCERPT:
        text, second, flags = gate_v4.excerpt_v4(gate.normalise(src), facts)
        data["excerpt"].append({"name": name, "source": src, "level": level(facts), "text": text, "second": second, "flags": flags})
    for c in data["caveat"]:
        assert c["want"] in c["kinds"], c
    for c in data["no_caveat"]:
        assert not c["kinds"], c
    for c in data["failure"]:
        assert c["want"] == c["reports"], c
    with open(out, "w", encoding="utf-8") as fh:
        json.dump(data, fh, ensure_ascii=False, indent=1)
        fh.write("\n")
    print(f"{out}: {len(data['caveat'])} caveat, {len(data['no_caveat'])} no-caveat, {len(data['failure'])} failure, "
          f"{len(data['normalise'])} normaliser and {len(data['excerpt'])} excerpt cases")

if __name__ == "__main__":
    main(sys.argv[1])
