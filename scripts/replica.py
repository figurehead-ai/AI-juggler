#!/usr/bin/env python3
"""AJ-E1531: a realistic replica of a heavy AI Juggler user, in a throwaway HOME.

Every hand walk and journey on release/0.1 runs against this, never the
maintainer's real data. It builds what a multi-account Mac looks like on
disk, with real-shaped files and no real content:

- `~/.claude` plus six Claude profiles (`~/.claude-<name>`), each with
  settings, `.claude.json` and months of `projects/<cwd>/<uuid>.jsonl`
  transcripts (some profiles already have a status line of their own);
- `~/.codex` and `~/.codex-work` with `sessions/Y/M/D/rollout-*.jsonl`
  rollouts, including `token_count` events with `rate_limits`;
- 13+ git repositories under `~/Dev`, among them three clones of one repo
  (`acme-web`, `acme-web2`, `acme-web3`) and agent worktrees under
  `<repo>/.claude/worktrees/<name>`, some of them since removed (their
  transcripts remain);
- project icons for AJ-E1532: Tauri, Electron and Xcode app icons, a
  favicon, a root logo and a `.github` logo (each a small drawn image, so
  a walk sees them), an oversized logo and a "logo" that isn't an image;
- shell aliases pointing `CLAUDE_CONFIG_DIR` / `CODEX_HOME` at profiles.

`live` then runs, while the walk goes on, live `claude` and `codex`
processes (the fake harness under those names) appending real-shaped
lines, a Claude desktop stand-in, a ChatGPT-like helper that isn't ours to
classify, and optional memory pressure.

`truth` prints the generator's own ground truth (`~/.replica/truth.json`):
accounts, projects, conversations per account and project, worktrees and
live sessions. It is independent of the app's readers, so an oracle such
as `scripts/qa/real_truth.py` can be checked against it too.

Nothing here reads or writes outside the HOME it is given, and it refuses
a HOME that looks real (one that already holds anything it didn't make).

Usage:
  replica.py build --home DIR [--seed N] [--days N] [--now ISO]
  replica.py live  --home DIR --harness PATH --desktop PATH
                   [--claude N] [--codex N] [--pressure-mb N] [--minutes N] [--work [--subagents N]]
  replica.py truth --home DIR
  replica.py conversation --folder DIR --cwd DIR --session ID [--entrypoint E] [--app-record DIR] [...]
  replica.py codex-thread --home DIR --cwd DIR --thread ID --originator O --source S [...]
  replica.py selftest
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import random
import shutil
import struct
import zlib
import hashlib
import signal
import subprocess
import sys
import time
import uuid
from pathlib import Path

MARKER = ".replica"
DOMAIN = "example.test"  # RFC 6761: never a real address

# Profiles: (folder suffix or "" for ~/.claude, plan, has its own status line)
CLAUDE_HOMES = [
    ("", "max", False),
    ("work", "max", True),
    ("personal", "pro", False),
    ("client-acme", "max", False),
    ("client-globex", "team", True),
    ("max-2", "max", False),
    ("oss", "pro", False),
]
CODEX_HOMES = [("", "plus"), ("work", "pro")]
# AJ-E3301: folders signed in to another folder's Account (several Apps on
# one subscription, D-62): their sign-in names the same person and team.
SAME_SIGN_IN = {"max-2": "default"}
# AJ-E3301: Claude app profiles on disk (`~/Library/Application Support/
# ClaudeProfiles/<name>`); `live` runs the first, the rest stay closed.
CLAUDE_APP_PROFILES = ["Work Max", "Side", "Client"]

# Projects: (name, kind, icon) — kind "repo" | "clone:<of>" ; icon kinds below.
PROJECTS = [
    ("acme-web", "repo", "tauri"),
    ("acme-web2", "clone:acme-web", "tauri"),
    ("acme-web3", "clone:acme-web", "tauri"),
    ("payments-api", "repo", None),
    ("marketing-site", "repo", "favicon"),
    ("mobile-app", "repo", "xcode"),
    ("infra", "repo", "electron"),
    ("docs-portal", "repo", "github-logo"),
    ("data-pipeline", "repo", None),
    ("design-system", "repo", "oversize"),
    ("cli-tools", "repo", "not-an-image"),
    ("ml-experiments", "repo", None),
    ("blog", "repo", "favicon"),
    ("AIJuggler", "repo", "tauri"),
    ("scratch", "repo", "logo"),
    ("codex-playground", "repo", None),
]
# Used only from Codex: a project the Claude history never mentions.
CODEX_ONLY = {"codex-playground"}
# Agent worktrees: (repo, name, state) — "present"; "removed" (the folder
# is gone, its transcripts remain); "pruned" (the folder is still there but
# its `.git` file isn't: git forgot it).
WORKTREES = [
    ("AIJuggler", "e15-manage-9b6a83", "removed"),
    ("AIJuggler", "pensive-curie-02e8fc", "removed"),
    ("AIJuggler", "e15-feedback-83da50", "present"),
    ("acme-web", "fix-epub-export-4c1d2e", "present"),
    ("acme-web2", "tidy-imports-7a0b11", "pruned"),
]

TOPICS = [
    "Fix the flaky login test", "Add pagination to the orders endpoint",
    "Why does the build fail on CI?", "Refactor the settings screen",
    "Write tests for the parser", "Bump dependencies and fix breakages",
    "Explain this stack trace", "Add dark mode to the dashboard",
    "Speed up the import job", "Review my migration", "Port the script to Rust",
    "Draft release notes", "Find the memory leak in the worker",
    "Add a retry to the uploader", "Clean up dead code in utils",
]
MODELS_CLAUDE = ["claude-opus-4-6", "claude-sonnet-4-5", "claude-opus-4-6"]
MODELS_CODEX = ["gpt-5-codex", "gpt-5"]


def iso(t: dt.datetime) -> str:
    return t.astimezone(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.") + f"{t.microsecond // 1000:03d}Z"


def claude_dir_name(cwd: str) -> str:
    """Claude Code's projects/ folder name for a cwd: every non-alphanumeric
    character becomes '-'."""
    return "".join(c if c.isalnum() else "-" for c in cwd)


def write_json(path: Path, value: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def touch(path: Path, when: dt.datetime) -> None:
    stamp = when.timestamp()
    os.utime(path, (stamp, stamp))


def refuse_real(home: Path) -> None:
    if home.exists() and any(home.iterdir()) and not (home / MARKER).exists():
        sys.exit(f"replica: {home} isn't empty and isn't a replica — refusing to touch it")
    real = Path(os.path.expanduser("~")).resolve()
    if home.resolve() == real:
        sys.exit("replica: that's your real HOME — refusing")


# ---------------------------------------------------------------- build


def scratch_git_env(base: dict[str, str] | None = None) -> dict[str, str]:
    """`base` (the environment) without git's repo-local variables, so git in a scratch folder never acts on the repo a hook runs for."""
    local = subprocess.run(["git", "rev-parse", "--local-env-vars"], capture_output=True, text=True).stdout.split()
    drop = {*local, "GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR"}
    return {k: v for k, v in (os.environ if base is None else base).items() if k not in drop}


def git(repo: Path, *args: str) -> None:
    env = {**scratch_git_env(), "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null",
           "HOME": str(repo), "GIT_AUTHOR_DATE": "2026-06-01T09:00:00Z",
           "GIT_COMMITTER_DATE": "2026-06-01T09:00:00Z"}
    subprocess.run(["git", "-C", str(repo), "-c", "user.name=Replica", "-c", f"user.email=replica@{DOMAIN}",
                    "-c", "init.defaultBranch=main", *args], check=True, env=env,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


PNG_1PX = bytes.fromhex(
    "89504e470d0a1a0a0000000d4948445200000001000000010806000000"
    "1f15c4890000000d49444154789c6360f8cfc0f01f0005fe02fea7d6a8"
    "c70000000049454e44ae426082")
def colour_of(name: str) -> tuple[int, int, int]:
    digest = hashlib.sha256(name.encode()).digest()
    return 60 + digest[0] % 160, 60 + digest[1] % 160, 60 + digest[2] % 160


def png_icon(name: str, size: int = 64) -> bytes:
    """A small drawn icon (a disc on a light tile), the same for a name."""
    r, g, b = colour_of(name)
    rows = []
    for y in range(size):
        row = bytearray([0])
        for x in range(size):
            inside = (x - size / 2 + 0.5) ** 2 + (y - size / 2 + 0.5) ** 2 <= (size * 0.36) ** 2
            row += bytes([r, g, b, 255]) if inside else bytes([238, 240, 245, 255])
        rows.append(bytes(row))
    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b"")


def svg_icon(name: str) -> str:
    r, g, b = colour_of(name)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="#eef0f5"/>'
            f'<path d="M5 18 L12 5 L19 18 Z" fill="rgb({r},{g},{b})"/></svg>\n')


def write_icon(repo: Path, kind: str | None) -> str | None:
    if kind == "tauri":
        path = repo / "src-tauri" / "icons" / "icon.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png_icon(repo.name))
    elif kind == "electron":
        path = repo / "build" / "icon.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(png_icon(repo.name))
    elif kind == "xcode":
        icons = repo / "MobileApp" / "Assets.xcassets" / "AppIcon.appiconset"
        icons.mkdir(parents=True, exist_ok=True)
        (icons / "icon-40.png").write_bytes(png_icon(repo.name + "-small", 40))
        path = icons / "icon-1024.png"
        path.write_bytes(png_icon(repo.name, 96))
    elif kind == "favicon":
        path = repo / "public" / "favicon.svg"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(svg_icon(repo.name))
    elif kind == "logo":
        path = repo / "logo.png"
        path.write_bytes(png_icon(repo.name))
    elif kind == "github-logo":
        path = repo / ".github" / "docs-logo.svg"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(svg_icon(repo.name))
    elif kind == "oversize":  # over 512 KB: must be refused
        path = repo / "logo.png"
        path.write_bytes(PNG_1PX + b"\0" * (600 * 1024))
    elif kind == "not-an-image":  # named like one, isn't: must be refused
        path = repo / "logo.png"
        path.write_text("this is not an image\n")
    else:
        return None
    return str(path.relative_to(repo))


def build_repos(home: Path, truth: dict) -> dict[str, Path]:
    dev = home / "Dev"
    repos: dict[str, Path] = {}
    for name, kind, icon in PROJECTS:
        repo = dev / name
        repo.mkdir(parents=True, exist_ok=True)
        (repo / "README.md").write_text(f"# {name}\n\nReplica project. No real content.\n")
        git(repo, "init", "-q")
        origin = kind.split(":", 1)[1] if kind.startswith("clone:") else name
        git(repo, "remote", "add", "origin", f"git@{DOMAIN}:replica/{origin}.git")
        git(repo, "add", "-A")
        git(repo, "commit", "-q", "-m", "Initial commit")
        repos[name] = repo
        truth["projects"][name] = {
            "path": str(repo), "origin": origin, "clone_of": origin if origin != name else None,
            "icon": write_icon(repo, icon), "icon_kind": icon, "conversations": 0,
        }
    for repo_name, wt, state in WORKTREES:
        repo = repos[repo_name]
        path = repo / ".claude" / "worktrees" / wt
        git(repo, "worktree", "add", "-q", "-b", f"claude/{wt}", str(path))
        if state == "removed":
            git(repo, "worktree", "remove", "--force", str(path))
        elif state == "pruned":
            (path / ".git").unlink()
            git(repo, "worktree", "prune")
        truth["worktrees"].append({"repo": repo_name, "name": wt, "path": str(path), "state": state})
    # Our own agent worktrees must never be projects; neither must a stray
    # folder with no git at all.
    (dev / "notes").mkdir(exist_ok=True)
    return repos


def claude_settings(own_status_line: bool) -> dict:
    settings: dict = {"model": "opus", "permissions": {"allow": ["Bash(npm test:*)"]}}
    if own_status_line:
        settings["statusLine"] = {"type": "command", "command": "~/.config/statusline.sh"}
    return settings


def claude_line(kind: str, cwd: str, session: str, branch: str, parent: str | None, at: dt.datetime,
                rng: random.Random, text: str = "", model: str = "", entrypoint: str | None = None) -> tuple[dict, str]:
    uid = str(uuid.UUID(int=rng.getrandbits(128)))
    base = {"parentUuid": parent, "isSidechain": False, "userType": "external", "cwd": cwd,
            "sessionId": session, "version": "2.1.296", "gitBranch": branch, "uuid": uid, "timestamp": iso(at)}
    # Where Claude Code says it runs, on every line it writes (`cli`, the
    # Claude app's `claude-desktop`, a script's `sdk-cli`).
    if entrypoint:
        base["entrypoint"] = entrypoint
    if kind == "user":
        base.update({"type": "user", "message": {"role": "user", "content": text}})
    else:
        inp = rng.randint(800, 60000)
        base.update({"type": "assistant", "message": {
            "id": f"msg_{uid[:12]}", "type": "message", "role": "assistant", "model": model,
            "content": [{"type": "text", "text": text or "Done. Replica reply."}], "stop_reason": "end_turn",
            "usage": {"input_tokens": inp // 10, "cache_creation_input_tokens": rng.randint(0, 4000),
                      "cache_read_input_tokens": inp, "output_tokens": rng.randint(40, 3000),
                      "service_tier": "standard"}}})
    return base, uid


def write_claude_conversation(folder: Path, cwd: str, branch: str, start: dt.datetime, rng: random.Random,
                              session: str | None = None, turns: int | None = None,
                              topic: str | None = None, said: str | None = None,
                              entrypoint: str | None = None, titled: bool = True) -> tuple[str, dt.datetime, int, str]:
    session = session or str(uuid.UUID(int=rng.getrandbits(128)))
    topic = topic or rng.choice(TOPICS)
    model = rng.choice(MODELS_CLAUDE)
    path = folder / claude_dir_name(cwd) / f"{session}.jsonl"
    path.parent.mkdir(parents=True, exist_ok=True)
    at, parent, tokens = start, None, 0
    # `titled=False`: no title line, as a short session Claude Code never
    # titled (its name then comes from its first ask, as `claude --resume`
    # shows it).
    lines = [json.dumps({"type": "summary", "summary": topic, "leafUuid": "leaf"})] if titled else []
    for turn in range(turns if turns is not None else rng.randint(2, 18)):
        line, parent = claude_line("user", cwd, session, branch, parent, at, rng,
                                   text=topic if turn == 0 else (said if turn == 1 and said else "Keep going."),
                                   entrypoint=entrypoint)
        lines.append(json.dumps(line))
        at += dt.timedelta(seconds=rng.randint(5, 240))
        # A reply that reads as one to what was asked (the 0.4.3 persona
        # walk M7 read "Done. Replica reply." back); no randomness drawn,
        # so every other part of a fixture stays as it was.
        reply = (f"On \u201c{topic}\u201d: I read the code it touches first. Here's what's going on, "
                 "and the change I'd make." if turn == 0 else
                 "Done: the change is in and the tests pass. Next I'd check the edge cases.")
        line, parent = claude_line("assistant", cwd, session, branch, parent, at, rng, text=reply, model=model,
                                   entrypoint=entrypoint)
        usage = line["message"]["usage"]
        tokens += usage["input_tokens"] + usage["output_tokens"]
        lines.append(json.dumps(line))
        at += dt.timedelta(seconds=rng.randint(20, 900))
    path.write_text("\n".join(lines) + "\n")
    touch(path, at)
    return session, at, tokens, topic


def codex_rollout(folder: Path, cwd: str, start: dt.datetime, rng: random.Random,
                  used: tuple[float, float] | None, *, thread: str | None = None, topic: str | None = None,
                  turns: int | None = None, originator: str = "codex_cli_rs",
                  source: str | None = None) -> tuple[str, dt.datetime, int, str, Path]:
    """A thread's rollout as Codex writes it. Who started it is its first
    line's `originator` (Codex CLI's `codex_cli_rs`, the Codex app's
    `Codex Desktop`, `codex exec`'s `codex_exec`) and, when given, from
    where its `source` (`cli`, `vscode`, `exec`); `used` is the rate
    limits its token counts report (`None`: none reported)."""
    thread = thread or str(uuid.UUID(int=rng.getrandbits(128)))
    topic = topic or rng.choice(TOPICS)
    day = folder / "sessions" / f"{start:%Y}" / f"{start:%m}" / f"{start:%d}"
    day.mkdir(parents=True, exist_ok=True)
    path = day / f"rollout-{start:%Y-%m-%dT%H-%M-%S}-{thread}.jsonl"
    at, tokens = start, 0
    meta = {"id": thread, "cwd": cwd, "cli_version": "0.160.0", "originator": originator,
            "history_mode": "paginated"}
    if source:
        meta.update({"timestamp": iso(at), "source": source, "model_provider": "openai", "git": {"branch": "main"}})
    lines = [{"timestamp": iso(at), "type": "session_meta", "payload": meta}]
    for turn in range(turns if turns is not None else rng.randint(2, 12)):
        at += dt.timedelta(seconds=rng.randint(10, 600))
        lines.append({"timestamp": iso(at), "type": "turn_context",
                      "payload": {"cwd": cwd, "model": rng.choice(MODELS_CODEX)}})
        lines.append({"timestamp": iso(at), "type": "response_item", "payload": {
            "type": "message", "role": "user", "content": [{"type": "input_text", "text": topic}]}})
        inp, out = rng.randint(2000, 80000), rng.randint(50, 4000)
        tokens += inp + out
        usage = {"input_tokens": inp, "cached_input_tokens": inp // 3, "output_tokens": out,
                 "reasoning_output_tokens": out // 4, "total_tokens": inp + out}
        # As Codex writes it: each response's usage once, keyed by its ids.
        lines.append({"timestamp": iso(at), "type": "token_usage_record", "payload": {
            "thread_id": thread, "turn_id": str(turn), "response_id": f"resp_{thread[:8]}_{turn}", "usage": usage}})
        resets = int((at + dt.timedelta(hours=rng.randint(1, 5))).timestamp())
        lines.append({"timestamp": iso(at), "type": "event_msg", "payload": {
            "type": "token_count", "info": {"total_token_usage": usage, "last_token_usage": usage},
            "rate_limits": None if used is None else {
                "primary": {"used_percent": used[0], "window_minutes": 300, "resets_at": resets},
                "secondary": {"used_percent": used[1], "window_minutes": 10080, "resets_at": resets + 400000},
            }}})
    path.write_text("\n".join(json.dumps(line) for line in lines) + "\n")
    touch(path, at)
    return thread, at, tokens, topic, path


def pad_newest_rollout(home: Path, truth: dict, mb: int) -> None:
    """QA batch 10: one Mac's rollouts were 6.6 GB, the newest the biggest,
    and the first index pass read each whole before anything showed. This
    makes the newest Codex rollout about `mb` MB with reasoning items
    (no tokens, no new ask), so the truth is unchanged and a walk sees the
    first pass on a large file."""
    newest = max((c for c in truth["conversations"] if c["tool"] == "codex"), key=lambda c: c["last"])
    path = next(home.glob(f".codex*/sessions/*/*/*/rollout-*{newest['id']}.jsonl"))
    stamp = path.stat().st_mtime
    lines = path.read_text().splitlines()
    first_at = json.loads(lines[0])["timestamp"]
    chunk = json.dumps({"timestamp": first_at, "type": "response_item", "payload": {
        "type": "reasoning", "summary": [], "content": [{"type": "reasoning_text", "text": "x" * 65_000}]}})
    with path.open("w") as out:
        out.write(lines[0] + "\n")
        for _ in range(mb * 1024 * 1024 // len(chunk)):
            out.write(chunk + "\n")
        out.write("\n".join(lines[1:]) + "\n")
    os.utime(path, (stamp, stamp))


def build(args: argparse.Namespace) -> None:
    home = Path(args.home).expanduser()
    refuse_real(home)
    if home.exists():
        shutil.rmtree(home)
    home.mkdir(parents=True)
    (home / MARKER).mkdir()
    rng = random.Random(args.seed)
    now = dt.datetime.fromisoformat(args.now) if args.now else dt.datetime.now(dt.timezone.utc)
    truth: dict = {"seed": args.seed, "now": iso(now), "home": str(home), "accounts": [], "projects": {},
                   "worktrees": [], "conversations": [], "live": []}
    repos = build_repos(home, truth)
    worktree_cwds = [(w["repo"], w["path"], f"claude/{w['name']}") for w in truth["worktrees"]]

    def cwd_pick(codex: bool = False) -> tuple[str, str, str]:
        if rng.random() < 0.12:
            repo, path, branch = rng.choice(worktree_cwds)
            return repo, path, branch
        name = rng.choice([n for n in repos if codex or n not in CODEX_ONLY])
        return name, str(repos[name]), rng.choice(["main", "main", "feature/x", "fix/y"])

    for suffix, plan, status_line in CLAUDE_HOMES:
        folder = home / (".claude" if not suffix else f".claude-{suffix}")
        label = suffix or "default"
        signed_in_as = SAME_SIGN_IN.get(label, label)
        write_json(folder / "settings.json", claude_settings(status_line))
        write_json(folder / ".claude.json", {"oauthAccount": {
            "emailAddress": f"{signed_in_as}@{DOMAIN}", "organizationName": f"Replica {signed_in_as}"},
            "numStartups": rng.randint(3, 400)})
        write_json(folder / ".credentials.json", {"claudeAiOauth": {
            "accessToken": "replica-not-a-real-token", "refreshToken": "replica-not-a-real-token",
            "expiresAt": int((now + dt.timedelta(days=30)).timestamp() * 1000), "subscriptionType": plan}})
        account = {"tool": "claude-code", "folder": str(folder), "label": label, "plan": plan,
                   "own_status_line": status_line, "conversations": 0, "signed_in_as": signed_in_as}
        truth["accounts"].append(account)
        for _ in range(rng.randint(25, 70)):
            project, cwd, branch = cwd_pick()
            start = now - dt.timedelta(days=rng.uniform(0.02, args.days))
            session, last, tokens, topic = write_claude_conversation(folder / "projects", cwd, branch, start, rng)
            truth["conversations"].append({"tool": "claude-code", "account": label, "project": project,
                                           "cwd": cwd, "id": session, "title": topic, "last": iso(last),
                                           "tokens": tokens})
            account["conversations"] += 1
            truth["projects"][project]["conversations"] += 1

    for suffix, plan in CODEX_HOMES:
        folder = home / (".codex" if not suffix else f".codex-{suffix}")
        label = f"codex-{suffix or 'default'}"
        (folder).mkdir(parents=True, exist_ok=True)
        (folder / "config.toml").write_text('model = "gpt-5-codex"\n')
        write_json(folder / "auth.json", {"OPENAI_API_KEY": None, "tokens": {
            "id_token": "replica-not-a-real-token", "access_token": "replica-not-a-real-token",
            "account_id": f"replica-{label}"}})
        # Its sign-in is the auth's account id, one per folder.
        account = {"tool": "codex", "folder": str(folder), "label": label, "plan": plan, "conversations": 0,
                   "signed_in_as": label}
        truth["accounts"].append(account)
        used = (round(rng.uniform(5, 85), 1), round(rng.uniform(5, 60), 1))
        account["limits"] = {"five_hour_used_percent": used[0], "weekly_used_percent": used[1]}
        for _ in range(rng.randint(15, 40)):
            project, cwd, _branch = cwd_pick(codex=True)
            start = now - dt.timedelta(days=rng.uniform(0.02, args.days))
            thread, last, tokens, topic, _ = codex_rollout(folder, cwd, start, rng, used)
            truth["conversations"].append({"tool": "codex", "account": label, "project": project, "cwd": cwd,
                                           "id": thread, "title": topic, "last": iso(last), "tokens": tokens})
            account["conversations"] += 1
            truth["projects"][project]["conversations"] += 1

    if args.large_rollout_mb:
        pad_newest_rollout(home, truth, args.large_rollout_mb)

    # AJ-E3301: Claude app profiles, the first run by `live`, the rest closed.
    profiles = home / "Library" / "Application Support" / "ClaudeProfiles"
    truth["claude_app_profiles"] = []
    for index, name in enumerate(CLAUDE_APP_PROFILES):
        (profiles / name).mkdir(parents=True, exist_ok=True)
        write_json(profiles / name / "config.json", {"replica": True})
        truth["claude_app_profiles"].append({"name": name, "running_in_live": index == 0})

    (home / ".zshrc").write_text("".join(
        f"alias claude-{s}='CLAUDE_CONFIG_DIR=~/.claude-{s} claude'\n" for s, _, _ in CLAUDE_HOMES if s)
        + "alias codex-work='CODEX_HOME=~/.codex-work codex'\n")
    status = home / ".config" / "statusline.sh"
    status.parent.mkdir(parents=True, exist_ok=True)
    status.write_text("#!/bin/sh\necho replica-status\n")
    status.chmod(0o755)
    write_json(home / MARKER / "truth.json", truth)
    print(summary(truth))


def summary(truth: dict) -> str:
    claude = [a for a in truth["accounts"] if a["tool"] == "claude-code"]
    codex = [a for a in truth["accounts"] if a["tool"] == "codex"]
    gone = sum(1 for w in truth["worktrees"] if w["state"] != "present")
    return (f"replica: {truth['home']}\n"
            f"  accounts: {len(claude)} Claude, {len(codex)} Codex\n"
            f"  projects: {len(truth['projects'])} (+{len(truth['worktrees'])} agent worktrees, {gone} removed or pruned)\n"
            f"  conversations: {len(truth['conversations'])}\n"
            f"  live: {len(truth['live'])}")


# ---------------------------------------------------------------- live


INFO_PLIST = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>{exe}</string>
<key>CFBundleName</key><string>{name}</string>
<key>CFBundleDisplayName</key><string>{name}</string>
<key>CFBundleIdentifier</key><string>test.aij-replica.{ident}</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
"""


# The system's tool that keeps the record of every app it has seen.
LSREGISTER = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"

# What would start a stand-in through LaunchServices (Gatekeeper's checks and
# its dialogs among them): never used; a stand-in starts from its own path.
NOT_A_START = {"open", "osascript"}


def copy_bare(source: str | Path, target: Path) -> None:
    """`source` copied to `target` as a plain executable file: its bytes and
    nothing else, never its extended attributes (a quarantine or provenance
    mark carried over made macOS call a stand-in "damaged" and say it was
    downloaded, in a dialog on the maintainer's screen, 2026-11-13)."""
    shutil.copyfile(source, target)
    os.chmod(target, 0o755)


def start(argv: list[str], **kwargs: object) -> subprocess.Popen:
    """A stand-in started by running its own executable, never through
    LaunchServices (`open`, NSWorkspace, AppleScript), so Gatekeeper's
    checks and dialogs are never part of it."""
    program = str(kwargs.get("executable") or argv[0])
    assert Path(program).name not in NOT_A_START, f"replica: {program} would start it through LaunchServices"
    assert Path(program).is_absolute() and Path(program).is_file(), f"replica: {program} isn't a stand-in's own file"
    return subprocess.Popen(argv, **kwargs)  # type: ignore[arg-type]


def make_bundle(bundle: Path, exe: str, source: str, nested: list[Path] | None = None) -> Path:
    """A fake `.app` macOS accepts: an Info.plist, its executable, and an
    ad-hoc signature over the whole bundle. A bare binary copied into
    `Contents/MacOS` keeps the linker's signature, which says the bundle
    has resources; macOS then calls the app damaged and shows a dialog on
    every launch (the coordinator, 2026-10-22). `codesign --verify
    --strict` must pass before anything starts from it. (`spctl` rejects
    every ad-hoc bundle, AI Juggler's own Dev builds included; that is not
    what raises the dialog, so it isn't the check.) It is named "AIJ
    Replica <name>" wherever the system names it (its executable keeps the
    name the app's process reader knows), carries no quarantine mark, and
    starts only from its own path ([`start`]); `replica.py teardown` takes
    it out of LaunchServices' records and deletes it."""
    target = bundle / "Contents" / "MacOS" / exe
    target.parent.mkdir(parents=True, exist_ok=True)
    copy_bare(source, target)
    ident = "".join(c if c.isalnum() else "-" for c in bundle.stem.lower())
    name = f"AIJ Replica {bundle.stem}"
    (bundle / "Contents" / "Info.plist").write_text(INFO_PLIST.format(exe=exe, ident=ident, name=name))
    if sys.platform == "darwin":
        subprocess.run(["xattr", "-dr", "com.apple.quarantine", str(bundle)],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for path in [*(nested or []), bundle]:
            subprocess.run(["codesign", "--force", "--sign", "-", str(path)], check=True,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        check = subprocess.run(["codesign", "--verify", "--strict", str(bundle)], capture_output=True, text=True)
        if check.returncode != 0:
            sys.exit(f"replica: {bundle.name} isn't a whole signed bundle, so nothing starts from it: {check.stderr.strip()}")
    return target


def live(args: argparse.Namespace) -> None:
    home = Path(args.home).expanduser()
    if not (home / MARKER / "truth.json").exists():
        sys.exit("replica: build it first (replica.py build --home DIR)")
    truth = json.loads((home / MARKER / "truth.json").read_text())
    rng = random.Random(args.seed + 1)
    bin_dir = home / MARKER / "bin"
    bin_dir.mkdir(exist_ok=True)
    # The names the app's process reader recognises: a `claude` CLI, and the
    # Claude desktop app's main executable.
    claude_bin = bin_dir / "claude"
    codex_bin = bin_dir / "codex"
    for target in (claude_bin, codex_bin):
        copy_bare(args.harness, target)
    # The desktop app runs each of its Code sessions from a bundled CLI;
    # the desktop app and a ChatGPT-like helper are bundles too. Each is a
    # whole, signed bundle (see `make_bundle`).
    bundled_bin = make_bundle(home / MARKER / "claude-code" / "2.1.0" / "claude.app", "claude", args.harness)
    app = make_bundle(home / MARKER / "Applications" / "Claude.app", "Claude", args.desktop)
    chatgpt = home / MARKER / "Applications" / "ChatGPT.app"
    helper = chatgpt / "Contents" / "Frameworks" / "ChatGPT Helper"
    helper.parent.mkdir(parents=True, exist_ok=True)
    copy_bare(args.desktop, helper)
    make_bundle(chatgpt, "ChatGPT", args.desktop, nested=[helper])

    procs: list[subprocess.Popen] = []
    # A clean environment: nothing from the shell running this (above
    # all no CLAUDE_* or CODEX_* pointing at a real setup).
    env_base = {"HOME": str(home), "PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "LANG": "en_US.UTF-8",
                "TMPDIR": os.environ.get("TMPDIR", "/tmp"), "USER": os.environ.get("USER", "replica")}
    claude_accounts = [a for a in truth["accounts"] if a["tool"] == "claude-code"]
    codex_accounts = [a for a in truth["accounts"] if a["tool"] == "codex"]
    projects = list(truth["projects"].values())
    truth["live"] = []
    def writer(options: list[str]) -> str:
        return "\x1f".join(options)

    for i in range(args.claude):
        account = claude_accounts[i % len(claude_accounts)]
        project = projects[(i * 3) % len(projects)]
        env = {**env_base}
        if account["label"] != "default":
            env["CLAUDE_CONFIG_DIR"] = account["folder"]
        # Every other one resumes a conversation it already had there
        # (`claude --resume <id>`); the rest start fresh (`claude`).
        earlier = [c for c in truth["conversations"]
                   if c["tool"] == "claude-code" and c["account"] == account["label"] and c["cwd"] == project["path"]]
        # Every third runs as the desktop app's Code sessions do: from its
        # bundled CLI, resuming with `--resume=<id>` (one word). A resumed
        # one of those sits idle, so only its id names its conversation
        # (nothing in its folder is newer than its start).
        app_run = i % 3 == 2
        exe = str(bundled_bin if app_run else claude_bin)
        idle = False
        if app_run and i % 2 == 1:
            # Any of the account's own conversations, in its own folder.
            mine = [c for c in truth["conversations"] if c["tool"] == "claude-code" and c["account"] == account["label"]]
            if mine:
                project = {"path": mine[0]["cwd"]}
                earlier = mine[:1]
        if i % 2 == 1 and earlier:
            session = earlier[0]["id"]
            argv = [exe, f"--resume={session}"] if app_run else [exe, "--resume", session]
            idle = app_run
        else:
            session = str(uuid.UUID(int=rng.getrandbits(128)))
            argv = [exe]
        folder = Path(account["folder"]) / "projects" / claude_dir_name(project["path"])
        options = ["--format", "claude", "--file", str(folder / f"{session}.jsonl"),
                   "--cwd", project["path"], "--session-id", session, "--every-ms", "4000"]
        if len(argv) == 1:
            options += ["--ask", rng.choice(TOPICS)]  # a fresh one starts with a real ask
        if idle:
            options += ["--idle"]
        elif args.work:
            # AJ-E805 R3a: each turn as a working Claude Code session writes
            # it (lines, sizes, a tool's child process), measured against a
            # real one (docs/qa/evidence/AJ-E805/idle-0.5.3.md).
            options += ["--work"]
            if args.subagents:
                # AJ-E805 R3 (0.5.4): and runs subagents as such a session
                # does, with this many finished ones beside it.
                options += ["--subagents", str(args.subagents)]
        if i == 0:
            # QA (the real setup): Claude Code runs its search helpers as the
            # same `claude` binary under another name (`ugrep`), and they can
            # outlive their session under a stray shell. One sits here, on
            # this account and in this project, started just before the
            # session: it must never count as one (it's in no truth list).
            helper_env = {**env, "AIJ_REPLICA_WRITE": writer([
                "--format", "claude", "--file", str(home / MARKER / "helper-scratch.jsonl"),
                "--cwd", project["path"], "--session-id", "helper", "--every-ms", "60000", "--idle"])}
            procs.append(start(["ugrep", "-r", "TODO", "."], executable=exe, cwd=project["path"],
                                          env=helper_env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL))
            truth["helpers"] = [{"name": "ugrep", "pid": procs[-1].pid, "account": account["label"],
                                 "project": Path(project["path"]).name}]
            time.sleep(0.2)
        env["AIJ_REPLICA_WRITE"] = writer(options)
        procs.append(start(argv, cwd=project["path"], env=env,
                                      stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL))
        truth["live"].append({"tool": "claude-code", "account": account["label"], "project": Path(project["path"]).name,
                              "id": session, "pid": procs[-1].pid})
    for i in range(args.codex):
        account = codex_accounts[i % len(codex_accounts)]
        project = projects[(i * 5 + 1) % len(projects)]
        thread = str(uuid.UUID(int=rng.getrandbits(128)))
        now = dt.datetime.now(dt.timezone.utc)
        day = Path(account["folder"]) / "sessions" / f"{now:%Y}" / f"{now:%m}" / f"{now:%d}"
        env = {**env_base, "CODEX_HOME": account["folder"]}
        env["AIJ_REPLICA_WRITE"] = writer([
            "--format", "codex", "--file", str(day / f"rollout-{now:%Y-%m-%dT%H-%M-%S}-{thread}.jsonl"),
            "--cwd", project["path"], "--session-id", thread, "--every-ms", "5000", "--ask", rng.choice(TOPICS),
            "--used", str(account["limits"]["five_hour_used_percent"]), str(account["limits"]["weekly_used_percent"])])
        procs.append(start([str(codex_bin)], cwd=project["path"], env=env,
                                      stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL))
        truth["live"].append({"tool": "codex", "account": account["label"], "project": Path(project["path"]).name,
                              "id": thread, "pid": procs[-1].pid})
    if args.desktop_app:
        procs.append(start([str(app), "--exit-after-secs", str(args.minutes * 60)],
                                      env={**env_base, "CLAUDE_CONFIG_DIR": claude_accounts[1]["folder"]}))
        procs.append(start([str(helper), "--exit-after-secs", str(args.minutes * 60)], env=env_base))
    if args.pressure_mb:
        procs.append(start([sys.executable, "-c", (
            "import time,sys\n"
            f"b=bytearray({args.pressure_mb}*1024*1024)\n"
            "for i in range(0,len(b),4096): b[i]=1\n"
            f"time.sleep({args.minutes * 60})\n")]))
    write_json(home / MARKER / "truth.json", truth)
    print(summary(truth))
    print(f"  running for {args.minutes} min; Ctrl-C stops everything")

    def stop(*_: object) -> None:
        for proc in procs:
            if proc.poll() is None:
                proc.terminate()
        for proc in procs:
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
        truth["live"] = []
        write_json(home / MARKER / "truth.json", truth)
        sys.exit(0)

    signal.signal(signal.SIGINT, stop)
    signal.signal(signal.SIGTERM, stop)
    deadline = time.monotonic() + args.minutes * 60
    while time.monotonic() < deadline:
        time.sleep(1)
    stop()


def replica_bundles(home: Path) -> list[Path]:
    """Every stand-in `.app` the replica made under `home`, outermost first
    (a nested one goes with its outer bundle)."""
    found = sorted((home / MARKER).rglob("*.app"), key=lambda path: len(path.parts))
    outer: list[Path] = []
    for bundle in found:
        if not any(parent in outer for parent in bundle.parents):
            outer.append(bundle)
    return outer


def teardown(args: argparse.Namespace) -> None:
    """The replica's stand-in apps out of LaunchServices' records, then
    deleted (every lab's teardown runs it before removing the lab): a stand-in
    left registered could be started by the system, outside the lab, and
    raise a dialog naming a damaged app (2026-11-13)."""
    home = Path(args.home).expanduser()
    lab_only(home)
    for bundle in replica_bundles(home):
        if sys.platform == "darwin" and Path(LSREGISTER).exists():
            subprocess.run([LSREGISTER, "-u", str(bundle)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        shutil.rmtree(bundle, ignore_errors=True)
        print(f"replica: {bundle.name} unregistered and deleted")


def lab_only(folder: Path) -> None:
    """The lab writers write only under a lab's or the replica's folder."""
    if "aij-lab" not in str(folder) and "aij-replica" not in str(folder):
        sys.exit(f"replica: {folder} isn't a lab's folder — refusing")


def write_app_record(records: Path, session: str, cwd: str, title: str, created: dt.datetime,
                     ended: dt.datetime, turns: int) -> Path:
    """The Claude app's own record of a Code-tab session, as its Code tab
    keeps one in the profile (`<profile>/claude-code-sessions/<account>/
    <org>/local_<id>.json`): the conversation it runs (`cliSessionId`), its
    folder, the app's title for it, when it was made and last active, not
    archived, and the empty lists a record starts with."""
    local = f"local_{uuid.uuid5(uuid.NAMESPACE_URL, f'aij-lab-record:{session}')}"

    def ms(at: dt.datetime) -> int:
        return int(at.timestamp() * 1000)

    record = {
        "sessionId": local, "cliSessionId": session, "cwd": cwd, "originCwd": cwd, "title": title,
        "createdAt": ms(created), "lastActivityAt": ms(ended), "lastFocusedAt": ms(ended), "isArchived": False,
        "completedTurns": turns, "model": MODELS_CLAUDE[0], "effort": "medium", "permissionMode": "default",
        "fromCliTranscript": False, "adoptedFromOtherSurface": False, "steeredByRemoteClient": False,
        "peerMessaged": False, "alwaysAllowedReasons": [], "gitAnchors": [], "peerReceipts": [], "prs": [],
        "publishedArtifacts": [], "remoteMcpServersConfig": [], "sessionPermissionUpdates": [],
        "shellFolders": [], "sideSessionNotes": [], "writtenBranches": [],
    }
    path = records / f"{local}.json"
    write_json(path, record)
    touch(path, ended)
    return path


# AJ-E3210 (F-rc3c-3): the split folder. One person, two Accounts: the
# personal plan (out of room) and a Team seat.
SPLIT_ACCOUNT = "replica-acct-same"
SPLIT_PERSONAL = "replica-org-personal"
SPLIT_TEAM = "replica-org-team"


def split(args: argparse.Namespace) -> None:
    """AJ-E3210: the rc3c walk's split folder, added to a built replica. A
    Claude app profile (`ClaudeProfiles/aij-test`) shares its Claude Code
    folder (`.claude-aij-test`) with that folder's CLI: the CLI is signed
    in to the Team seat (its credential), the app to the personal plan (its
    own records' folder names), and the app's Code tab ran there last, so
    the folder's state file holds the app's sign-in. A folder of the
    personal plan's own (`.claude-personal-max`) and both Accounts' meter
    readings in the profile (the personal plan at 100%, the Team seat at 7%)
    come with it. What each App is on is written to the truth's `split`."""
    home = Path(args.home).expanduser()
    if not (home / MARKER).is_dir():
        sys.exit(f"replica: {home} isn't a built replica — refusing")
    now = dt.datetime.fromisoformat(args.now) if args.now else dt.datetime.now(dt.timezone.utc)

    def sign_in(org: str) -> dict:
        return {"oauthAccount": {"accountUuid": SPLIT_ACCOUNT, "organizationUuid": org,
                                 "emailAddress": f"same@{DOMAIN}", "organizationName": f"Replica {org}"}}

    shared, personal = home / ".claude-aij-test", home / ".claude-personal-max"
    for folder, org in ((shared, SPLIT_PERSONAL), (personal, SPLIT_PERSONAL)):
        write_json(folder / "settings.json", claude_settings(False))
        write_json(folder / ".claude.json", sign_in(org))
        write_json(folder / ".credentials.json", {"claudeAiOauth": {"accessToken": "replica-not-a-real-token"}})
    cwd = str(home / "repos" / "acme-web")
    project = shared / "projects" / claude_dir_name(cwd)
    # A terminal run on the Team seat, then the app's Code tab (the newest).
    for minutes, session, entry in ((30, "aaaaaaaa-0000-4000-8000-000000000001", "cli"),
                                    (5, "aaaaaaaa-0000-4000-8000-000000000002", "claude-desktop")):
        at = now - dt.timedelta(minutes=minutes)
        line, _ = claude_line("user", cwd, session, "main", None, at, random.Random(session),
                              "Explain this stack trace", entrypoint=entry)
        path = project / f"{session}.jsonl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(line) + "\n")
        touch(path, at)
    instance = home / "Library" / "Application Support" / "ClaudeProfiles" / "aij-test"
    write_json(instance / "config.json", {"replica": True})
    records = instance / "claude-code-sessions" / SPLIT_ACCOUNT / SPLIT_PERSONAL
    write_app_record(records, "aaaaaaaa-0000-4000-8000-000000000002", cwd, "Explain this stack trace",
                     now - dt.timedelta(minutes=6), now - dt.timedelta(minutes=5), 2)
    t_ms = int(now.timestamp() * 1000)
    write_json(instance / "plan-usage-history.json", {"version": 1, "samples": [
        {"org": SPLIT_TEAM, "t": t_ms - 120_000, "u": {"fh": 4, "sd": 7}},
        {"org": SPLIT_PERSONAL, "t": t_ms - 60_000, "u": {"fh": 100, "sd": 100}}]})
    # The Team seat's own record folder in the profile's instance, as the
    # meter's org has: the profile used it once, before it signed in again.
    (instance / "claude-code-sessions" / SPLIT_ACCOUNT / SPLIT_TEAM).mkdir(parents=True, exist_ok=True)
    truth_path = home / MARKER / "truth.json"
    truth = json.loads(truth_path.read_text())
    truth["split"] = {
        "folder": str(shared), "profile": str(instance), "personal_folder": str(personal),
        "cli_app_on": "team", "desktop_app_on": "personal", "personal_out": True,
    }
    write_json(truth_path, truth)
    print(f"replica: the split folder in {shared} (its CLI on the Team seat, its Claude app profile on the personal plan)")


def conversation(args: argparse.Namespace) -> None:
    """A lab session's conversation (the 0.4 scenario seeder, `conversation =
    true`; `past` and `script_runs` on a Claude App): a few harmless turns
    in Claude Code's own format, in the App's folder
    (`<folder>/projects/<cwd>/<session>.jsonl`), ended a minute ago (or
    `--ago-minutes` before that). `--topic` is its title and first ask,
    `--said` its second (persona D3: a session found by its title or by
    what was said); `--untitled` leaves the title out, so `--topic` is
    only its first ask. `--entrypoint` is where Claude Code says it ran (`cli`,
    `claude-desktop`, a script's `sdk-cli`); `--app-record DIR` adds the
    Claude app's own record of it in DIR (a profile's
    `claude-code-sessions/<account>/<org>`), as a Code-tab session has.
    `--open-turn` (AJ-E2312, K3's "may be stuck"): its last turn started
    and never ended, as a stuck turn lies on disk: an ask, and a reply
    that began a tool call whose result never came, last written
    `--ago-minutes` (plus one) ago. Only under a lab's or the replica's
    folder."""
    folder = Path(args.folder)
    lab_only(folder)
    if args.app_record:
        lab_only(Path(args.app_record))
    rng = random.Random(args.session)
    ended = dt.datetime.now(dt.timezone.utc) - dt.timedelta(minutes=1 + args.ago_minutes)
    start = ended - dt.timedelta(minutes=9 + 2 * args.turns)
    session, _, _, topic = write_claude_conversation(folder / "projects", args.cwd, "main", start, rng,
                                                     session=args.session, turns=args.turns,
                                                     topic=args.topic, said=args.said, entrypoint=args.entrypoint,
                                                     titled=not args.untitled)
    path = folder / "projects" / claude_dir_name(args.cwd) / f"{session}.jsonl"
    if getattr(args, "open_turn", False):
        open_turn(path, args.cwd, session, ended, rng, args.entrypoint)
    touch(path, ended)
    written = {"path": str(path), "session": session, "topic": topic}
    if args.app_record:
        record = write_app_record(Path(args.app_record), session, args.cwd, topic, start, ended, args.turns)
        written["record"] = str(record)
    print(json.dumps(written))


def open_turn(path: Path, cwd: str, session: str, at: dt.datetime, rng: random.Random,
              entrypoint: str | None) -> None:
    """A turn that started at `at` and never ended, after `path`'s last
    line: an ask, and Claude's reply beginning a tool call (`stop_reason`
    `tool_use`) whose result never came back."""
    last = json.loads(path.read_text().splitlines()[-1])
    model = last.get("message", {}).get("model") or rng.choice(MODELS_CLAUDE)
    ask, parent = claude_line("user", cwd, session, "main", last.get("uuid"), at - dt.timedelta(seconds=20), rng,
                              text="Run the whole test suite and fix what fails.", entrypoint=entrypoint)
    call, _ = claude_line("assistant", cwd, session, "main", parent, at, rng, text="Running the whole suite first.",
                          model=model, entrypoint=entrypoint)
    call["message"]["content"].append({"type": "tool_use", "id": f"toolu_{call['uuid'][:12]}", "name": "Bash",
                                       "input": {"command": "npm test", "description": "Run the test suite"}})
    call["message"]["stop_reason"] = "tool_use"
    with path.open("a") as out:
        out.write(json.dumps(ask) + "\n" + json.dumps(call) + "\n")


# Codex's thread store (`state_<n>.sqlite`'s `threads`), its columns as
# Codex 0.160 keeps them (indexes, triggers and references left out).
CODEX_THREADS = """create table if not exists threads (
    id TEXT PRIMARY KEY, rollout_path TEXT NOT NULL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL,
    source TEXT NOT NULL, model_provider TEXT NOT NULL, cwd TEXT NOT NULL, title TEXT NOT NULL,
    sandbox_policy TEXT NOT NULL, approval_mode TEXT NOT NULL, tokens_used INTEGER NOT NULL DEFAULT 0,
    has_user_event INTEGER NOT NULL DEFAULT 0, archived INTEGER NOT NULL DEFAULT 0, archived_at INTEGER,
    git_sha TEXT, git_branch TEXT, git_origin_url TEXT, cli_version TEXT NOT NULL DEFAULT '',
    first_user_message TEXT NOT NULL DEFAULT '', agent_nickname TEXT, agent_role TEXT,
    memory_mode TEXT NOT NULL DEFAULT 'enabled', model TEXT, reasoning_effort TEXT, agent_path TEXT,
    created_at_ms INTEGER, updated_at_ms INTEGER, thread_source TEXT, preview TEXT NOT NULL DEFAULT '',
    recency_at INTEGER NOT NULL DEFAULT 0, recency_at_ms INTEGER NOT NULL DEFAULT 0,
    history_mode TEXT NOT NULL DEFAULT 'legacy', name TEXT, is_pinned INTEGER NOT NULL DEFAULT 0,
    thread_section_id TEXT, section_position INTEGER, section_entered_at_ms INTEGER, project_id TEXT,
    originator TEXT, daybreak_enabled BOOLEAN, creator_user_id TEXT, creator_account_id TEXT,
    attached_thread_parent_id TEXT)"""


def codex_thread(args: argparse.Namespace) -> None:
    """A lab's Codex thread (the 0.4 scenario seeder's `past` and
    `script_runs` on a Codex App): its rollout in the Codex home `--home`,
    as Codex writes one, started by `--originator` from `--source` (Codex
    CLI: `codex_cli_rs`, `cli`; the Codex app: `Codex Desktop`, `vscode`;
    `codex exec`: `codex_exec`, `exec`), ended a minute ago (or
    `--ago-minutes` before that), reporting no rate limits; and its row in
    the home's thread store (`state_5.sqlite`, kept in WAL mode, as Codex
    keeps it), which Codex's own surfaces list from. Only under a lab's or
    the replica's folder."""
    import sqlite3

    home = Path(args.home)
    lab_only(home)
    rng = random.Random(args.thread)
    ended = dt.datetime.now(dt.timezone.utc) - dt.timedelta(minutes=1 + args.ago_minutes)
    start = ended - dt.timedelta(minutes=10 * args.turns)
    thread, last, tokens, topic, path = codex_rollout(
        home, args.cwd, start, rng, None, thread=args.thread, topic=args.topic, turns=args.turns,
        originator=args.originator, source=args.source)
    db = sqlite3.connect(home / "state_5.sqlite")
    try:
        db.execute("pragma journal_mode=wal")
        db.execute(CODEX_THREADS)
        made, done = int(start.timestamp()), int(last.timestamp())
        row = {
            "id": thread, "rollout_path": str(path), "created_at": made, "updated_at": done, "source": args.source,
            "model_provider": "openai", "cwd": args.cwd, "title": topic,
            "sandbox_policy": json.dumps({"type": "workspace-write"}), "approval_mode": "on-request",
            "tokens_used": tokens, "has_user_event": 1, "git_branch": "main", "cli_version": "0.160.0",
            "first_user_message": topic, "model": MODELS_CODEX[0], "created_at_ms": made * 1000,
            "updated_at_ms": done * 1000, "preview": topic, "recency_at": done, "recency_at_ms": done * 1000,
            "history_mode": "paginated", "originator": args.originator,
        }
        db.execute(f"insert or replace into threads ({', '.join(row)}) values ({', '.join('?' * len(row))})",
                   list(row.values()))
        db.commit()
    finally:
        db.close()
    print(json.dumps({"path": str(path), "thread": thread, "topic": topic}))


def selftest() -> None:
    """Determinism, the refusal and the shapes the app reads."""
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        ns = lambda home: argparse.Namespace(home=home, seed=7, days=30, now="2026-10-21T12:00:00+00:00", large_rollout_mb=0)
        truths = []
        for name in ("a", "b"):
            build(ns(f"{tmp}/{name}"))
            truth = json.loads((Path(tmp) / name / MARKER / "truth.json").read_text())
            truths.append(json.dumps({**truth, "home": ""}, sort_keys=True).replace(f"{tmp}/{name}", "~"))
        assert truths[0] == truths[1], "the same seed builds the same replica"
        home = Path(tmp) / "a"
        truth = json.loads((home / MARKER / "truth.json").read_text())
        assert len([a for a in truth["accounts"] if a["tool"] == "claude-code"]) == 7
        assert len(truth["projects"]) >= 13
        assert {w["state"] for w in truth["worktrees"]} == {"present", "removed", "pruned"}
        for conversation in truth["conversations"]:
            assert conversation["project"] in truth["projects"]
        # AJ-E1532: every kind of icon, drawn; the two that must be refused.
        icons = {p["icon_kind"]: Path(p["path"]) / p["icon"] for p in truth["projects"].values() if p["icon"]}
        assert set(icons) == {"tauri", "electron", "xcode", "favicon", "logo", "github-logo", "oversize", "not-an-image"}
        for kind in ("tauri", "electron", "xcode", "logo"):
            assert icons[kind].read_bytes().startswith(b"\x89PNG") and icons[kind].stat().st_size < 512 * 1024, kind
        assert icons["oversize"].stat().st_size > 512 * 1024
        assert not icons["not-an-image"].read_bytes().startswith(b"\x89PNG")
        # Every transcript line is JSON; Claude's folder is named from the cwd.
        claude = list((home / ".claude-work" / "projects").glob("*/*.jsonl"))
        assert claude and all(c.parent.name == claude_dir_name(json.loads(c.read_text().splitlines()[1])["cwd"])
                              for c in claude)
        for path in list(home.glob(".claude*/projects/*/*.jsonl")) + list(home.glob(".codex*/sessions/*/*/*/*.jsonl")):
            for line in path.read_text().splitlines():
                json.loads(line)
        rollout = next(home.glob(".codex/sessions/*/*/*/rollout-*.jsonl")).read_text()
        assert '"rate_limits"' in rollout and '"used_percent"' in rollout
        # The pruned worktree is a folder git no longer knows.
        pruned = next(w for w in truth["worktrees"] if w["state"] == "pruned")
        assert Path(pruned["path"]).is_dir() and not (Path(pruned["path"]) / ".git").exists()
        # A HOME that isn't a replica is refused, and never touched.
        real = Path(tmp) / "someone"
        real.mkdir()
        (real / "keep.txt").write_text("mine")
        try:
            build(ns(str(real)))
            raise AssertionError("a non-replica HOME was accepted")
        except SystemExit:
            pass
        assert (real / "keep.txt").read_text() == "mine"
        # AJ-E3210: the split folder, added to it.
        split(argparse.Namespace(home=str(home), now="2026-10-21T12:00:00+00:00"))
        split_truth = json.loads((home / MARKER / "truth.json").read_text())["split"]
        state = json.loads((home / ".claude-aij-test" / ".claude.json").read_text())["oauthAccount"]
        assert state["organizationUuid"] == SPLIT_PERSONAL, "the app wrote last"
        assert (home / ".claude-aij-test" / ".credentials.json").is_file(), "its CLI is signed in"
        newest = max((home / ".claude-aij-test" / "projects").glob("*/*.jsonl"), key=lambda p: p.stat().st_mtime)
        assert json.loads(newest.read_text())["entrypoint"] == "claude-desktop"
        assert (Path(split_truth["profile"]) / "claude-code-sessions" / SPLIT_ACCOUNT / SPLIT_PERSONAL).is_dir()
        lab_writers(Path(tmp))
        if sys.platform == "darwin":
            stand_in_bundles(Path(tmp))
    print("replica selftest: OK")


def stand_in_bundles(tmp: Path) -> None:
    """A stand-in app (2026-11-13: a replica Claude.app raised "'Claude' is
    damaged and can't be opened" on the maintainer's screen): named as the
    replica's wherever the system names it, its executable still "Claude";
    no quarantine mark, even from a marked source; whole and signed; started
    only from its own path; and gone, records and all, after teardown."""
    import plistlib

    lab = tmp / "aij-lab-stand-ins"
    source = tmp / "marked-binary"
    shutil.copyfile("/usr/bin/true", source)
    os.chmod(source, 0o755)
    subprocess.run(["xattr", "-w", "com.apple.quarantine", "0081;00000000;replica-test;", str(source)], check=True)
    bundle = lab / MARKER / "Applications" / "Claude.app"
    make_bundle(bundle, "Claude", str(source))
    info = plistlib.loads((bundle / "Contents" / "Info.plist").read_bytes())
    assert info["CFBundleName"] == info["CFBundleDisplayName"] == "AIJ Replica Claude", info
    assert info["CFBundleExecutable"] == "Claude", info
    marks = subprocess.run(["xattr", "-r", str(bundle)], capture_output=True, text=True, check=True).stdout
    assert "com.apple.quarantine" not in marks, f"quarantined: {marks}"
    source_marks = subprocess.run(["xattr", str(source)], capture_output=True, text=True, check=True).stdout
    assert "com.apple.quarantine" in source_marks, "the test's source was marked"
    for refused in (["open", str(bundle)], ["/usr/bin/open", "-a", str(bundle)], ["osascript", "-e", "x"], ["Claude"]):
        try:
            start(refused)
            raise AssertionError(f"started through LaunchServices or by name: {refused}")
        except AssertionError as refusal:
            assert str(refusal).startswith("replica:"), refusal
    teardown(argparse.Namespace(home=str(lab)))
    assert not bundle.exists() and replica_bundles(lab) == [], "teardown leaves no stand-in app"


def lab_writers(tmp: Path) -> None:
    """The lab writers (the 0.4 scenario seeder's): a Code-tab session says
    so on every line and has the Claude app's record of it; a Codex
    thread's first line and its store row say who started it; neither
    writes outside a lab."""
    import contextlib
    import io
    import sqlite3

    lab = tmp / "aij-lab-writers"
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        conversation(argparse.Namespace(
            folder=str(lab / "code"), cwd=str(lab / "repos/web"), session="0a1b2c3d-0000-4000-8000-000000000001",
            turns=2, topic="Fix the flaky login test", said=None, ago_minutes=60, entrypoint="claude-desktop",
            app_record=str(lab / "profile/claude-code-sessions/acct/org"), untitled=False))
        for n, (originator, source) in enumerate((("Codex Desktop", "vscode"), ("codex_exec", "exec"))):
            codex_thread(argparse.Namespace(
                home=str(lab / "codex"), cwd=str(lab / "repos/web"), thread=f"0a1b2c3d-0000-4000-8000-00000000001{n}",
                originator=originator, source=source, turns=2, topic=None, ago_minutes=0))
        conversation(argparse.Namespace(
            folder=str(lab / "term"), cwd=str(lab / "repos/api"), session="0a1b2c3d-0000-4000-8000-000000000002",
            turns=2, topic="Tidy the settings page", said=None, ago_minutes=0, entrypoint=None, app_record=None,
            untitled=True))
        conversation(argparse.Namespace(
            folder=str(lab / "term"), cwd=str(lab / "repos/api"), session="0a1b2c3d-0000-4000-8000-000000000003",
            turns=2, topic="Fix the build", said=None, ago_minutes=10, entrypoint="cli", app_record=None,
            untitled=False, open_turn=True))
    written = [json.loads(line) for line in out.getvalue().splitlines()]
    # An open turn: its ask, then a tool call never answered, written
    # eleven minutes ago (K3's "may be stuck").
    stuck = Path(written[4]["path"])
    tail = [json.loads(line) for line in stuck.read_text().splitlines()[-2:]]
    assert tail[0]["type"] == "user" and tail[1]["type"] == "assistant", tail
    assert tail[1]["message"]["stop_reason"] == "tool_use" and tail[1]["message"]["content"][-1]["type"] == "tool_use"
    assert tail[1]["parentUuid"] == tail[0]["uuid"]
    import time as _time
    assert 10 * 60 <= _time.time() - stuck.stat().st_mtime <= 12 * 60, stuck.stat().st_mtime
    # Untitled: no title line; the topic is only its first ask.
    bare = [json.loads(line) for line in Path(written[3]["path"]).read_text().splitlines()]
    assert all(line["type"] != "summary" for line in bare), bare[0]
    assert bare[0]["type"] == "user" and "Tidy the settings page" in json.dumps(bare[0]["message"]), bare[0]
    lines = [json.loads(line) for line in Path(written[0]["path"]).read_text().splitlines()]
    assert all(line.get("entrypoint") == "claude-desktop" for line in lines if line["type"] in ("user", "assistant"))
    record = json.loads(Path(written[0]["record"]).read_text())
    assert record["cliSessionId"] == written[0]["session"] and record["sessionId"] == Path(written[0]["record"]).stem
    assert record["title"] == "Fix the flaky login test" and record["isArchived"] is False
    first = json.loads(Path(written[1]["path"]).read_text().splitlines()[0])
    assert first["payload"]["originator"] == "Codex Desktop" and first["payload"]["source"] == "vscode"
    db = sqlite3.connect(lab / "codex" / "state_5.sqlite")
    rows = sorted(db.execute("select source, originator, archived from threads"))
    db.close()
    assert rows == [("exec", "codex_exec", 0), ("vscode", "Codex Desktop", 0)], rows
    try:
        conversation(argparse.Namespace(folder=str(tmp / "someone"), cwd="/", session="x", turns=1, topic=None,
                                        said=None, ago_minutes=0, entrypoint=None, app_record=None,
                                        untitled=False))
        raise AssertionError("a folder outside a lab was written")
    except SystemExit:
        pass


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    b = sub.add_parser("build")
    b.add_argument("--home", required=True)
    b.add_argument("--seed", type=int, default=1531)
    b.add_argument("--days", type=float, default=120)
    b.add_argument("--now")
    b.add_argument("--large-rollout-mb", type=int, default=0,
                   help="make the newest Codex rollout about this many MB (a first pass on a large file)")
    l = sub.add_parser("live")
    l.add_argument("--home", required=True)
    l.add_argument("--harness", required=True, help="the fake-harness binary")
    l.add_argument("--desktop", required=True, help="the fake-desktop binary")
    l.add_argument("--seed", type=int, default=1531)
    l.add_argument("--claude", type=int, default=6)
    l.add_argument("--codex", type=int, default=2)
    l.add_argument("--no-desktop", dest="desktop_app", action="store_false")
    l.add_argument("--pressure-mb", type=int, default=0)
    l.add_argument("--minutes", type=int, default=60)
    l.add_argument("--work", action="store_true",
                   help="the Claude stand-ins write each turn as a working session does (AJ-E805 R3a)")
    l.add_argument("--subagents", type=int, default=0, metavar="N",
                   help="with --work: each working Claude stand-in runs subagents, N finished ones beside it (AJ-E805 R3)")
    c = sub.add_parser("conversation", help="a lab session's conversation, a few harmless turns")
    c.add_argument("--folder", required=True, help="the App's Claude Code folder")
    c.add_argument("--cwd", required=True)
    c.add_argument("--session", required=True, help="its id (the file's name)")
    c.add_argument("--turns", type=int, default=3)
    c.add_argument("--topic", help="its title and first ask (default: one of the replica's)")
    c.add_argument("--said", help="its second ask, for a search of what was said")
    c.add_argument("--untitled", action="store_true", help="no title line: --topic is only its first ask")
    c.add_argument("--ago-minutes", type=int, default=0, help="how long before now it ended")
    c.add_argument("--entrypoint", help="where Claude Code says it ran: cli, claude-desktop, sdk-cli")
    c.add_argument("--app-record", help="also the Claude app's record of it, in this records folder")
    c.add_argument("--open-turn", action="store_true",
                   help="its last turn started and never ended (a tool call with no result), as a stuck one lies")
    x = sub.add_parser("codex-thread", help="a lab's Codex thread: its rollout and its row in the thread store")
    x.add_argument("--home", required=True, help="the Codex home")
    x.add_argument("--cwd", required=True)
    x.add_argument("--thread", required=True, help="its id")
    x.add_argument("--originator", required=True, help="who started it: codex_cli_rs, Codex Desktop, codex_exec")
    x.add_argument("--source", required=True, help="from where: cli, vscode, exec")
    x.add_argument("--turns", type=int, default=2)
    x.add_argument("--topic", help="its first ask (default: one of the replica's)")
    x.add_argument("--ago-minutes", type=int, default=0, help="how long before now it ended")
    s = sub.add_parser("split", help="AJ-E3210: a Claude app profile and its CLI on one folder, two sign-ins")
    s.add_argument("--home", required=True)
    s.add_argument("--now")
    t = sub.add_parser("truth")
    t.add_argument("--home", required=True)
    d = sub.add_parser("teardown", help="the stand-in apps out of LaunchServices' records, then deleted")
    d.add_argument("--home", required=True)
    sub.add_parser("selftest")
    args = parser.parse_args()
    if args.command == "build":
        build(args)
    elif args.command == "live":
        live(args)
    elif args.command == "conversation":
        conversation(args)
    elif args.command == "codex-thread":
        codex_thread(args)
    elif args.command == "split":
        split(args)
    elif args.command == "teardown":
        teardown(args)
    elif args.command == "selftest":
        selftest()
    else:
        print(json.dumps(json.loads((Path(args.home).expanduser() / MARKER / "truth.json").read_text()), indent=2))


if __name__ == "__main__":
    main()
