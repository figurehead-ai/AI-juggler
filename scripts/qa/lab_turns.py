#!/usr/bin/env python3
"""0.5.2 RW1: the lab's Codex CLI threads whose last turn edits, for the
feed's diff stat (AJ-E3713 R6a) and the turn review (AJ-E3820) on a Codex
conversation. The Claude Code side is live: the lab stand-in's `lab: KIND`
turns (scripts/qa/lab_standin.sh, its header).

`seed` writes two threads in the lab's Codex App's folder, as Codex CLI
writes them in a terminal outside AI Juggler (a rollout under
`sessions/YYYY/MM/DD/` and its row in the thread store, `state_5.sqlite`,
the replica's own schema), each ended a minute ago:

- `cx-patch` in web: one `apply_patch` that updates src/api/client.py
  (+2 −1) and adds src/api/retry.py (+9): 2 files +11 −1; the reply says
  the tests pass.
- `cx-delete` in api: one `apply_patch` that deletes src/old_handlers.py
  and updates src/routes.py: a delete carries no line counts, so the post
  shows 2 files and no lines; the reply says the tests weren't run.
  Ended 2.5 hours before the first, so each is its own post (the feed rolls
  up one App's work within two hours into one).

Run again (a fixture that has aged), it removes each thread's earlier
rollout first, so a thread never has two files.

The folder is the lab's Codex App's, read from the lab's Dev data
(`accounts`, read-only); every path written is inside the lab and the
lab's own repos are only named, never written. Nothing real is read.

`seed-app` (AJ-E3705 Part B, the stand-up feed, scenario SU1) writes the
Claude app's Code-tab sessions into the lab's Claude app profiles, as the
Code tab keeps them: each conversation's transcript in the profile's
Claude Code folder (`ClaudeCodeProfiles/<profile>/projects/<cwd>/<id>.jsonl`,
`entrypoint: claude-desktop` on every line) and the app's own record of
it (`ClaudeProfiles/<profile>/claude-code-sessions/<account>/<org>/
local_<id>.json`, its `cliSessionId` naming the transcript). Generic
content only; every turn ends on the agent's words or a question, with
edits, a test run and its result as Claude Code writes them:

- work-max: Date parser (api, 12 min ago: 4 files, 92 tests pass, its
  reply says the title), Release checks, Cart endpoints and Login
  refactor (shop, within two hours: one App's rollup: passing, stopped
  halfway, a failing test), Migrations (db: a failed command), Gallery
  lazy loading (web, three turns 5½ hours ago: a thread ending on a
  question);
- personal: Release steps (docs: an answer, no edits).

Seed right before the walk (0.5.5 J4), in the same sitting as the lab's
own setup: every time written here is relative to the moment it runs (the
Gallery thread 5½ hours back, the others minutes back), so fixtures written
hours ahead have aged out of the windows the walk reads; and the setup's
running and stuck sessions (`qa_scenario_seed.rs`, `LIVE_SECS`) live at
most 60 minutes. A stand-in started by hand (a sheet's outside-session
line) lives `AIJ_LAB_STANDIN_SECS` (lab_standin.sh; default 3600): set it to
the walk's span.

  lab_turns.py seed --home /tmp/aij-lab-rw1 [--dry-run]
  lab_turns.py seed-app --home /tmp/aij-lab-su1 [--work work-max] [--personal personal] [--dry-run]
  lab_turns.py --selftest
"""
from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import json
import sqlite3
import sys
import tempfile
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = "Library/Application Support/AI Juggler Dev"

THREADS = [
    {
        "id": "cx-patch", "project": "web", "ask": "Add a retry helper to the API client",
        "patch": ("*** Begin Patch\n*** Update File: {cwd}/src/api/client.py\n@@ def get(path):\n"
                  "-    return session.get(BASE + path)\n+    from .retry import retry\n"
                  "+    return retry(lambda: session.get(BASE + path))\n"
                  "*** Add File: {cwd}/src/api/retry.py\n+import time\n+\n+def retry(call, tries=3):\n"
                  "+    for n in range(tries):\n+        try:\n+            return call()\n+        except OSError:\n"
                  "+            time.sleep(0.1 * 2 ** n)\n+    return call()\n*** End Patch"),
        "reply": "I added a retry helper in retry.py and used it in client.py. The tests pass.",
    },
    {
        "id": "cx-delete", "project": "api", "ask": "Remove the old handlers module",
        "patch": ("*** Begin Patch\n*** Delete File: {cwd}/src/old_handlers.py\n"
                  "*** Update File: {cwd}/src/routes.py\n@@\n-from .old_handlers import routes\n"
                  "+from .handlers import routes\n*** End Patch"),
        "reply": "I removed the old handlers module and pointed routes.py at the new one. I have not run the tests.",
    },
]


def lab_only(path: Path, lab: Path) -> None:
    resolved = path.resolve()
    if not (str(resolved).startswith(("/tmp/", "/private/tmp/")) and "aij-lab" in str(resolved)
            and resolved.is_relative_to(lab.resolve())):
        sys.exit(f"lab_turns: {path} isn't inside the lab {lab}; refusing")


def replica():
    spec = importlib.util.spec_from_file_location("replica", ROOT / "scripts" / "replica.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def codex_folder(lab: Path) -> Path:
    db = lab / DATA / "juggler.sqlite"
    if not db.exists():
        sys.exit(f"lab_turns: no Dev data at {db} (lab_scenario.sh setup first)")
    # Read-only: through its shared memory while Dev runs on it, else (a
    # WAL database closed cleanly has none) as the unchanging file it is.
    rows = None
    for mode in ("mode=ro", "immutable=1"):
        try:
            con = sqlite3.connect(f"{db.as_uri()}?{mode}", uri=True)
            try:
                rows = con.execute("select state_dir from accounts where provider_id = 'codex'").fetchall()
                break
            finally:
                con.close()
        except sqlite3.OperationalError:
            continue
    if rows is None:
        sys.exit(f"lab_turns: {db} can't be read")
    if len(rows) != 1:
        sys.exit(f"lab_turns: the lab has {len(rows)} Codex Apps' folders; it needs one")
    return Path(rows[0][0])


def iso(at: dt.datetime) -> str:
    return at.strftime("%Y-%m-%dT%H:%M:%S.") + "%03dZ" % (at.microsecond // 1000)


def rollout(thread: dict, cwd: str, ended: dt.datetime) -> tuple[str, list[str], dt.datetime]:
    """A thread's rollout lines, as Codex CLI 0.16x writes one turn."""
    tid = str(uuid.uuid5(uuid.NAMESPACE_URL, "aij-lab-rw1/" + thread["id"]))
    at = ended - dt.timedelta(seconds=40)
    start = at
    lines = []

    def put(kind: str, payload: dict) -> None:
        nonlocal at
        lines.append(json.dumps({"timestamp": iso(at), "type": kind, "payload": payload}, separators=(",", ":")))
        at += dt.timedelta(seconds=4)

    put("session_meta", {"id": tid, "timestamp": iso(at), "cwd": cwd, "originator": "codex_cli_rs",
                         "cli_version": "0.163.0", "source": "cli", "model_provider": "openai",
                         "git": {"branch": "main"}, "history_mode": "paginated"})
    put("turn_context", {"cwd": cwd, "model": "gpt-5.1-codex"})
    put("event_msg", {"type": "task_started"})
    put("event_msg", {"type": "user_message", "message": thread["ask"]})
    put("response_item", {"type": "message", "role": "user", "content": [{"type": "input_text", "text": thread["ask"]}]})
    put("response_item", {"type": "custom_tool_call", "name": "apply_patch", "call_id": "call_" + thread["id"],
                          "input": thread["patch"].format(cwd=cwd), "status": "completed"})
    put("response_item", {"type": "custom_tool_call_output", "call_id": "call_" + thread["id"],
                          "output": "Success. Updated the following files."})
    put("response_item", {"type": "message", "role": "assistant",
                          "content": [{"type": "output_text", "text": thread["reply"]}]})
    put("event_msg", {"type": "agent_message", "message": thread["reply"]})
    put("event_msg", {"type": "task_complete", "last_agent_message": thread["reply"]})
    return tid, lines, start


def seed(lab: Path, dry_run: bool) -> list[str]:
    folder = codex_folder(lab)
    lab_only(folder, lab)
    writes = []
    ended = dt.datetime.now(dt.timezone.utc) - dt.timedelta(minutes=1)
    rep = replica() if not dry_run else None
    for n, thread in enumerate(THREADS):
        cwd = str((lab / "repos" / thread["project"]).resolve())
        lab_only(Path(cwd), lab)
        # The second one 2.5 h earlier: past the feed's same-verb window
        # (2 h), so each thread is its own post, not one rollup.
        done = ended - dt.timedelta(minutes=150 * n)
        tid, lines, start = rollout(thread, cwd, done)
        day = folder / "sessions" / f"{start:%Y}" / f"{start:%m}" / f"{start:%d}"
        path = day / f"rollout-{start:%Y-%m-%dT%H-%M-%S}-{tid}.jsonl"
        # Written again (the sheet's fixture-age step): the thread's earlier
        # rollout goes, so one thread never has two files (two threads of
        # one id, as the RW1 re-walk's set-up found).
        older = [old for old in (folder / "sessions").glob(f"*/*/*/rollout-*-{tid}.jsonl") if old != path]
        for old in older:
            lab_only(old, lab)
            writes.append(f"{old} (removed: {thread['id']}'s earlier rollout)")
        writes.append(f"{path} ({thread['id']}, {len(lines)} lines, in {thread['project']})")
        if dry_run:
            continue
        for old in older:
            old.unlink()
        day.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(lines) + "\n")
        db = sqlite3.connect(folder / "state_5.sqlite")
        try:
            db.execute("pragma journal_mode=wal")
            db.execute(rep.CODEX_THREADS)
            made, last = int(start.timestamp()), int(done.timestamp())
            row = {"id": tid, "rollout_path": str(path), "created_at": made, "updated_at": last, "source": "cli",
                   "model_provider": "openai", "cwd": cwd, "title": thread["ask"],
                   "sandbox_policy": json.dumps({"type": "workspace-write"}), "approval_mode": "on-request",
                   "tokens_used": 24000, "has_user_event": 1, "git_branch": "main", "cli_version": "0.163.0",
                   "first_user_message": thread["ask"], "model": "gpt-5.1-codex", "created_at_ms": made * 1000,
                   "updated_at_ms": last * 1000, "preview": thread["ask"], "recency_at": last,
                   "recency_at_ms": last * 1000, "history_mode": "paginated", "originator": "codex_cli_rs"}
            db.execute(f"insert or replace into threads ({', '.join(row)}) values ({', '.join('?' * len(row))})",
                       list(row.values()))
            db.commit()
        finally:
            db.close()
        writes.append(f"{folder / 'state_5.sqlite'} (its row)")
    return writes


# ---- the Claude app's Code-tab sessions (seed-app) ---------------------------

PROFILES = "Library/Application Support/ClaudeProfiles"
CODE_PROFILES = "Library/Application Support/ClaudeCodeProfiles"

# (id, owner, project, title, turns): each turn (minutes ago it ends, ask,
# files changed (path, lines added), command run (and whether it fails),
# reply).
APP_SESSIONS = [
    ("parser", "work", "api", "Date parser", [
        (12, "Make the date parser read ISO week dates", [("src/parse.ts", 40), ("src/weeks.ts", 52), ("src/parse.test.ts", 20), ("README.md", 6)],
         ("npm test", False, "Tests: 92 passed, 92 total"),
         "I rewrote the date parser so it reads ISO week dates. All 92 tests pass."),
    ]),
    ("steps", "personal", "docs", "Release steps", [
        (41, "What are the release steps?", [], None, "Tag first, then run the Nightly job; Promote moves it to Beta."),
    ]),
    ("checks", "work", "shop", "Release checks", [
        (70, "Run the release checks", [("checks/release.ts", 9), ("checks/list.md", 3)], ("npm run checks", False, "12 checks passed"),
         "I ran every release check and they all pass."),
    ]),
    ("cart", "work", "shop", "Cart endpoints", [
        (95, "Add the cart endpoints", [("src/cart/routes.ts", 40), ("src/cart/totals.ts", 16), ("src/cart/refund.ts", 8)], None,
         "I added the cart endpoints, but I couldn't finish the refund one."),
    ]),
    ("login", "work", "shop", "Login refactor", [
        (110, "Move the session code into its own module", [("src/session/index.ts", 60), ("src/login.ts", 20), ("src/session/cookie.ts", 30), ("src/session/store.ts", 18), ("src/login.test.ts", 12)],
         ("npm test", True, "Tests: 1 failed, 40 passed, 41 total"), "I moved the session code into its own module. One login test fails now."),
    ]),
    ("migrations", "work", "db", "Migrations", [
        (170, "Run the database migration", [("migrations/0042_orders.sql", 14)], ("npm run migrate", True, 'relation "orders" already exists'),
         "I couldn't run the migration: the orders table already exists."),
    ]),
    ("gallery", "work", "web", "Gallery lazy loading", [
        (348, "Lazy-load the gallery images", [(f"src/gallery/{n}.tsx", 10) for n in ("Grid", "Item", "Lazy", "Image", "Alt", "index")],
         ("npm test", True, "Tests: 2 failed, 46 passed, 48 total"), "I tried lazy loading on the gallery, but 2 of the 48 tests fail now."),
        (329, "Roll it back but keep the alt-text fixes", [(f"src/gallery/{n}.tsx", 4) for n in ("Grid", "Item", "Lazy", "Image", "index")],
         ("npm test", False, "Tests: 48 passed, 48 total"), "I rolled the lazy loading back and kept the alt-text fixes. All 48 tests pass."),
        (320, "What next?", [], None, "Should I try again with a batch of 10 images?"),
    ]),
]


def app_folders(lab: Path, profile: str) -> tuple[Path, Path]:
    """A lab Claude app profile's Claude Code folder and its records'
    folder (`claude-code-sessions/<account>/<org>`: the one its signed-in
    setup made)."""
    code = lab / CODE_PROFILES / profile
    sessions = lab / PROFILES / profile / "claude-code-sessions"
    records = sorted(p for p in sessions.glob("*/*") if p.is_dir()) if sessions.is_dir() else []
    if not code.is_dir() or not records:
        sys.exit(f"lab_turns: the lab has no signed-in Claude app profile {profile!r} "
                 f"(its {code} and a records folder under {sessions}); lab_scenario.sh setup SU1 first")
    return code, records[0]


def app_conversation(session: str, cwd: str, turns: list, now: dt.datetime) -> tuple[list[str], dt.datetime, dt.datetime]:
    """A Code-tab conversation's lines, as Claude Code writes them."""
    lines: list[str] = []
    parent = None
    n = 0

    def put(kind: str, at: dt.datetime, content) -> None:
        nonlocal parent, n
        n += 1
        uid = str(uuid.uuid5(uuid.NAMESPACE_URL, f"aij-lab-su1/{session}/{n}"))
        line = {"parentUuid": parent, "isSidechain": False, "userType": "external", "cwd": cwd, "sessionId": session,
                "version": "2.1.296", "gitBranch": "main", "entrypoint": "claude-desktop", "type": kind, "uuid": uid,
                "timestamp": iso(at)}
        if kind == "user":
            line["message"] = {"role": "user", "content": content}
        else:
            line["message"] = {"id": f"msg_{uid[:12]}", "type": "message", "role": "assistant", "model": "claude-opus-4-6",
                               "content": content, "stop_reason": "end_turn" if content[-1]["type"] == "text" else "tool_use",
                               "usage": {"input_tokens": 1200, "output_tokens": 300}}
        lines.append(json.dumps(line, separators=(",", ":")))
        parent = uid

    first = None
    for ago, ask, files, command, reply in turns:
        end = now - dt.timedelta(minutes=ago)
        at = end - dt.timedelta(seconds=10 + 6 * (len(files) + 2))
        first = first or at
        put("user", at, ask)
        for k, (name, added) in enumerate(files):
            at += dt.timedelta(seconds=3)
            call = f"e{ago}-{k}"
            new = "\n".join(f"line {i}" for i in range(added + 1))
            put("assistant", at, [{"type": "tool_use", "id": call, "name": "Edit",
                                   "input": {"file_path": f"{cwd}/{name}", "old_string": "line 0", "new_string": new}}])
            at += dt.timedelta(seconds=2)
            put("user", at, [{"type": "tool_result", "tool_use_id": call, "content": "The file has been updated."}])
        if command:
            run, fails, output = command
            at += dt.timedelta(seconds=3)
            call = f"b{ago}"
            put("assistant", at, [{"type": "tool_use", "id": call, "name": "Bash", "input": {"command": run}}])
            at += dt.timedelta(seconds=4)
            put("user", at, [{"type": "tool_result", "tool_use_id": call, "content": output, "is_error": fails}])
        put("assistant", end, [{"type": "text", "text": reply}])
    return lines, first, now - dt.timedelta(minutes=turns[-1][0])


def seed_app(lab: Path, work: str, personal: str, dry_run: bool) -> list[str]:
    now = dt.datetime.now(dt.timezone.utc)
    rep = replica()
    folders = {"work": app_folders(lab, work), "personal": app_folders(lab, personal)}
    writes = []
    for sid, owner, project, title, turns in APP_SESSIONS:
        code, records = folders[owner]
        lab_only(code, lab)
        lab_only(records, lab)
        cwd = str((lab / "repos" / project).resolve())
        lab_only(Path(cwd), lab)
        session = str(uuid.uuid5(uuid.NAMESPACE_URL, f"aij-lab-su1/{sid}"))
        lines, start, end = app_conversation(session, cwd, turns, now)
        path = code / "projects" / rep.claude_dir_name(cwd) / f"{session}.jsonl"
        writes.append(f"{path} ({title}, {len(turns)} turn{'s' if len(turns) > 1 else ''}, in {project})")
        writes.append(f"{records} (the Claude app's record of {title}, cliSessionId {session})")
        if dry_run:
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"type": "summary", "summary": title, "leafUuid": "leaf"}) + "\n" + "\n".join(lines) + "\n")
        rep.touch(path, end)
        rep.write_app_record(records, session, cwd, title, start, end, len(turns))
    return writes


def selftest() -> None:
    with tempfile.TemporaryDirectory(prefix="aij-lab-turns-", dir="/tmp") as tmp:
        lab = Path(tmp)
        tid, lines, _ = rollout(THREADS[0], "/w", dt.datetime.now(dt.timezone.utc))
        kinds = [json.loads(line)["payload"].get("type") for line in lines]
        assert "user_message" in kinds and "custom_tool_call" in kinds and "task_complete" in kinds, kinds
        assert all('": ' not in line.split('"input"')[0] for line in lines), "compact JSON"
        lines, _, _ = app_conversation("s-1", "/w", APP_SESSIONS[0][4], dt.datetime.now(dt.timezone.utc))
        parsed = [json.loads(line) for line in lines]
        assert all(one["entrypoint"] == "claude-desktop" and one["sessionId"] == "s-1" for one in parsed)
        assert parsed[-1]["message"]["content"][-1]["type"] == "text", "a turn ends on the agent's words"
        assert [one["message"]["content"][0]["name"] for one in parsed if one["type"] == "assistant" and one["message"]["content"][0]["type"] == "tool_use"] == ["Edit"] * 4 + ["Bash"]
        for bad in (Path("/Users/someone/.codex"), lab.parent):
            try:
                lab_only(bad, lab)
            except SystemExit:
                continue
            raise AssertionError(f"{bad} wasn't refused")
    print("lab_turns selftest: ok")


def main() -> None:
    if sys.argv[1:] == ["--selftest"]:
        selftest()
        return
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("seed")
    s.add_argument("--home", required=True)
    s.add_argument("--dry-run", action="store_true")
    a = sub.add_parser("seed-app")
    a.add_argument("--home", required=True)
    a.add_argument("--work", default="work-max")
    a.add_argument("--personal", default="personal")
    a.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    lab = Path(args.home)
    lab_only(lab, lab)
    written = seed_app(lab, args.work, args.personal, args.dry_run) if args.cmd == "seed-app" else seed(lab, args.dry_run)
    for line in written:
        removing = "(removed:" in line
        verb = ("would remove " if removing else "would write ") if args.dry_run else ("" if removing else "wrote ")
        print(verb + line)


if __name__ == "__main__":
    main()
