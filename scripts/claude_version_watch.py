#!/usr/bin/env python3
"""Item 1h (0.5.7): the daily watch for new Claude versions.

The maintainer, 2026-12-05: "a system that checks constantly Claude versions
and alerts us so we can validate it and update our system". The Claude app
updated itself to a new version on 2026-12-04 and nobody noticed. This
watch reads two public version sources once a day:

- the Claude app: its public release notes (Markdown), whose entries start
  with `**v<version>**`. The app's own update feed needs a per-install
  device id, so it is not asked (docs/design/claude-version-watch.md);
- Claude Code: the npm registry's `@anthropic-ai/claude-code` latest.

A version is already handled when the manifest
`crates/juggler-adapters/src/claude_move/known_formats.json` lists it as
checked (`app.checked`; `verified_on_code` for Claude Code), or when an
issue titled "Claude <app|Code> <version>: verify formats" names it or a
newer version (open or closed). Otherwise the watch opens that issue with
the verification checklist, or, when an older one for the same product is
still open, renames it to the new version and comments, so at most one
stays open per product. The issues are the only state: no cache, no secret,
GITHUB_TOKEN through the gh CLI. Only version metadata is fetched.

A source that is down or answers without a version is a warning, never an
issue. --dry-run prints what it would open or rename instead (it still
reads the existing issues when --repo is given, read-only).

Usage: claude_version_watch.py [--repo OWNER/NAME] [--dry-run]
       claude_version_watch.py --selftest   (recorded fixtures, no network)
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

import tool_versions
from tool_versions import FeedError, _vkey, http_fetch, version_ok

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "crates/juggler-adapters/src/claude_move/known_formats.json"
FIXTURES = ROOT / "scripts/fixtures/claude_version_watch"
LABEL = "claude-version"
APP_NOTES = "https://claude.com/docs/cowork/changelog.md"
CODE_NPM = "https://registry.npmjs.org/@anthropic-ai%2Fclaude-code/latest"
CODE_NOTES = "https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md"
TITLE = re.compile(r"^Claude (app|Code) (\S+): verify formats$")
NOTES_HEADING = re.compile(r"^\*\*v([0-9][0-9A-Za-z.+-]{0,63})\*\*\s*$", re.M)
BUNDLED_CODE = re.compile(r"Bundled Claude Code version:\s*([0-9][0-9A-Za-z.+-]{0,63}?)\.?\s*$", re.M)
DATE = re.compile(r"^(\d{4}-\d{2}-\d{2})\s*$", re.M)


@dataclass(frozen=True)
class Product:
    key: str  # app | code (also the word in the title: app | Code)
    word: str
    url: str
    source: str


APP = Product("app", "app", APP_NOTES, f"the Claude app's public release notes ({APP_NOTES})")
CODE = Product("code", "Code", CODE_NPM, "the npm registry, package `@anthropic-ai/claude-code`")
PRODUCTS = (APP, CODE)


@dataclass(frozen=True)
class Found:
    version: str
    date: str | None = None
    bundled_code: str | None = None
    notes: str | None = None


@dataclass(frozen=True)
class Issue:
    number: int
    title: str
    state: str  # OPEN | CLOSED

    @property
    def parsed(self) -> tuple[str, str] | None:
        match = TITLE.match(self.title)
        return (match.group(1), match.group(2)) if match else None


# --- reading the sources -------------------------------------------------

def parse_app_notes(body: bytes) -> Found:
    """The newest version in the release notes, with its date and the
    Claude Code version it bundles when the entry says so."""
    text = body.decode("utf-8", "replace")
    headings = list(NOTES_HEADING.finditer(text))
    if not headings:
        raise FeedError("no version heading in the release notes")
    best = max(headings, key=lambda m: _vkey(version_ok(m.group(1))))
    following = [h.start() for h in headings if h.start() > best.start()]
    entry = text[best.end():following[0] if following else best.end() + 4000]
    date = DATE.search(entry)
    code = BUNDLED_CODE.search(entry)
    return Found(best.group(1), date.group(1) if date else None,
                 version_ok(code.group(1)) if code else None, APP_NOTES.removesuffix(".md"))


def parse_code_npm(body: bytes) -> Found:
    data = json.loads(body)
    if not isinstance(data, dict):
        raise FeedError("not an object")
    version = version_ok(data.get("version"))
    return Found(version, notes=CODE_NOTES)


PARSERS: dict[str, Callable[[bytes], Found]] = {"app": parse_app_notes, "code": parse_code_npm}


def read_source(product: Product, fetch: Callable[[str], bytes]) -> Found:
    try:
        return PARSERS[product.key](fetch(product.url))
    except FeedError:
        raise
    except (ValueError, KeyError) as error:
        raise FeedError(f"{type(error).__name__}: {str(error)[:80]}") from error


# --- what is already verified --------------------------------------------

def verified(manifest: dict) -> dict[str, set[str]]:
    """The versions the manifest lists as checked, per product."""
    app = manifest.get("app", {}).get("checked", [])
    code: set[str] = set()
    for entry in manifest.get("entries", {}).values():
        if isinstance(entry, dict):
            code.update(v for v in entry.get("verified_on_code", []) if isinstance(v, str))
    return {"app": {v for v in app if isinstance(v, str)}, "code": code}


# --- the decision --------------------------------------------------------

@dataclass(frozen=True)
class Plan:
    kind: str  # none | create | rename
    title: str
    why: str
    body: str = ""
    number: int | None = None
    comment: str = ""


def title_for(product: Product, version: str) -> str:
    return f"Claude {product.word} {version}: verify formats"


def checklist(product: Product, found: Found) -> str:
    manifest_key = "`app.checked` (and `app.accept`)" if product is APP else "`verified_on_code` of the entries it touches"
    what = "The Claude app" if product is APP else "Claude Code"
    lines = [
        f"{what} has a new public version: **{found.version}**"
        + (f" ({found.date})" if found.date else "") + ".",
        "",
        f"Source: {product.source}.",
    ]
    if found.bundled_code:
        lines.append(f"It bundles Claude Code {found.bundled_code}.")
    if found.notes:
        lines.append(f"Release notes: {found.notes}")
    lines += [
        "",
        "Moves, Undo and the usage meter read this version's own files and logs. Check them:",
        "",
        "- [ ] On the reference Mac, with this version installed and each profile opened once: "
        "`python3 scripts/claude_compat_check.py`. Verdict: ok / drift / unknown_version "
        "(note any entry and key it names here).",
        "- [ ] The move live test on the lab profiles (aij-test to the Dev lab profile): "
        "the conversation is in the target profile on disk, and Undo puts it back.",
        "- [ ] The usage meter: the Claude app still writes `plan-usage-history.json`, and "
        "`~/Library/Logs/Claude/main*.log` still shows the tray-poll gate lines "
        "\"[plan-usage] config: poll requires tray open within …\" and "
        "\"background poll paused: tray not opened recently\".",
        "- [ ] Claude Code's `/usage` and statusline usage source still refreshes.",
        "- [ ] The shape checks and the fidelity register (release_scope lists due gates).",
        f"- [ ] Once verified: add {found.version} to {manifest_key} in "
        "`crates/juggler-adapters/src/claude_move/known_formats.json`, then close this issue.",
        "",
        "Opened by `scripts/claude_version_watch.py` (.github/workflows/tool-versions.yml). "
        "A newer version renames this issue while it is open.",
    ]
    return "\n".join(lines)


def plan(product: Product, found: Found, checked: set[str], issues: list[Issue]) -> Plan:
    title = title_for(product, found.version)
    if found.version in checked:
        return Plan("none", title, "listed as checked in known_formats.json")
    mine = [(i, p[1]) for i in issues if (p := i.parsed) and p[0] == product.word]
    for issue, version in mine:
        if version == found.version or _vkey(version) > _vkey(found.version):
            return Plan("none", title, f"seen in issue #{issue.number} ({issue.state.lower()})")
    open_older = sorted((x for x in mine if x[0].state == "OPEN"), key=lambda x: _vkey(x[1]))
    if open_older:
        issue, old = open_older[-1]
        comment = (f"A newer version is out: **{found.version}** (this issue was for {old}). "
                   f"Verify on {found.version}; the checklist above applies to it.")
        if found.notes:
            comment += f"\n\nRelease notes: {found.notes}"
        return Plan("rename", title, f"issue #{issue.number} for {old} is still open",
                    number=issue.number, comment=comment)
    return Plan("create", title, "not seen before", body=checklist(product, found))


# --- issues --------------------------------------------------------------

class GhIssues(tool_versions.GhIssues):
    """The verify-formats issues through the gh CLI (tool_versions' `_gh`:
    GITHUB_TOKEN as GH_TOKEN)."""

    def list(self) -> list[Issue]:
        out = self._gh("issue", "list", "--repo", self.repo, "--state", "all",
                       "--search", '"verify formats" in:title', "--json", "number,title,state", "--limit", "200")
        return [Issue(int(r["number"]), r["title"], r["state"]) for r in json.loads(out or "[]")
                if TITLE.match(r.get("title", ""))]

    def apply(self, step: Plan) -> None:
        if step.kind == "create":
            try:
                self._gh("label", "create", LABEL, "--repo", self.repo, "--color", "5319E7",
                         "--description", "A new Claude app or Claude Code version to verify (item 1h)")
            except RuntimeError:
                pass  # it is there already
            self._gh("issue", "create", "--repo", self.repo, "--title", step.title, "--body", step.body,
                     "--label", LABEL)
        elif step.kind == "rename":
            self._gh("issue", "edit", str(step.number), "--repo", self.repo, "--title", step.title)
            self._gh("issue", "comment", str(step.number), "--repo", self.repo, "--body", step.comment)


def describe(step: Plan) -> str:
    if step.kind == "create":
        return f"--- would open: {step.title}\n{step.body}\n"
    if step.kind == "rename":
        return f"--- would rename #{step.number} to: {step.title}\n--- and comment:\n{step.comment}\n"
    return f"--- nothing to do for {step.title.removesuffix(': verify formats')}: {step.why}\n"


# --- the run -------------------------------------------------------------

def run(fetch, manifest: dict, issues: list[Issue], apply, say=print) -> list[Plan]:
    checked = verified(manifest)
    steps: list[Plan] = []
    for product in PRODUCTS:
        try:
            found = read_source(product, fetch)
        except Exception as error:  # a source that's down is a warning, never an issue
            say(f"::warning::Claude {product.word}: could not read {product.url} "
                f"({type(error).__name__}: {str(error)[:100]})")
            continue
        step = plan(product, found, checked[product.key], issues)
        say(f"Claude {product.word}: newest public version {found.version}: {step.kind} ({step.why})")
        if step.kind != "none":
            try:
                apply(step)
            except Exception as error:  # try again tomorrow
                say(f"::warning::Claude {product.word}: could not update the issues ({str(error)[:100]})")
                continue
        steps.append(step)
    return steps


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--selftest", action="store_true")
    parser.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", ""))
    parser.add_argument("--dry-run", action="store_true", help="print the issues instead of opening them")
    args = parser.parse_args(argv)
    if args.selftest:
        return selftest()
    try:
        manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        print(f"claude_version_watch: cannot read {MANIFEST.name}: {error}", file=sys.stderr)
        return 1
    if not args.repo and not args.dry_run:
        print("claude_version_watch: no --repo or GITHUB_REPOSITORY", file=sys.stderr)
        return 1
    gh = GhIssues(args.repo) if args.repo else None
    existing: list[Issue] = []
    if gh:
        try:
            existing = gh.list()
        except RuntimeError as error:
            if not args.dry_run:
                print(f"claude_version_watch: cannot list issues: {error}", file=sys.stderr)
                return 1
            print(f"::warning::cannot list issues ({error}); assuming none")
    elif args.dry_run:
        print("claude_version_watch: no --repo; assuming no existing issues")
    apply = (lambda step: print(describe(step))) if args.dry_run else gh.apply
    steps = run(http_fetch, manifest, existing, apply)
    if args.dry_run:
        for step in steps:
            if step.kind == "none":
                print(describe(step))
    print(f"claude_version_watch: {sum(s.kind != 'none' for s in steps)} issue change(s)"
          + (" (dry run, nothing written)" if args.dry_run else ""))
    return 0


# --- selftest ------------------------------------------------------------

def selftest() -> int:
    failures: list[str] = []

    def check(ok: bool, what: str) -> None:
        if not ok:
            failures.append(what)

    def fixture(name: str) -> bytes:
        return (FIXTURES / name).read_bytes()

    files = {APP.url: "app-notes.md", CODE.url: "npm-latest.json"}

    def ok_fetch(url: str) -> bytes:
        return fixture(files[url])

    # The parsers: the newest heading wins even out of order; its date and bundled Code.
    app = parse_app_notes(fixture("app-notes.md"))
    check(app == Found("9.200.1", "2030-01-02", "3.0.5", "https://claude.com/docs/cowork/changelog"), f"app parse {app}")
    code = parse_code_npm(fixture("npm-latest.json"))
    check(code.version == "3.0.7", f"code parse {code}")
    for bad, parser in ((b"# Changelog\nnothing here\n", parse_app_notes), (b'{"version": "<b>"}', parse_code_npm),
                        (b"[]", parse_code_npm)):
        try:
            parser(bad)
            check(False, f"malformed refused: {bad!r}")
        except (FeedError, ValueError):
            pass

    manifest = json.loads(fixture("known-formats.json"))
    checked = verified(manifest)
    check(checked == {"app": {"9.100.0"}, "code": {"3.0.1", "3.0.2"}}, f"verified {checked}")
    # The real manifest reads too.
    real = verified(json.loads(MANIFEST.read_text(encoding="utf-8")))
    check(bool(real["app"]) and bool(real["code"]), "the real manifest names checked versions")

    # Not seen: one new issue with the whole checklist.
    step = plan(APP, app, checked["app"], [])
    check(step.kind == "create" and step.title == "Claude app 9.200.1: verify formats", f"create {step}")
    for needle in ("scripts/claude_compat_check.py", "ok / drift / unknown_version", "aij-test",
                   "Undo", "plan-usage-history.json", "poll requires tray open within",
                   "background poll paused: tray not opened recently", "main*.log", "/usage",
                   "known_formats.json", "`app.checked`", "bundles Claude Code 3.0.5", "(2030-01-02)"):
        check(needle in step.body, f"checklist names {needle!r}")
    step = plan(CODE, code, checked["code"], [])
    check(step.kind == "create" and step.title == "Claude Code 3.0.7: verify formats"
          and "`verified_on_code`" in step.body, f"code create {step.title}")
    # Checked in the manifest: nothing.
    check(plan(APP, Found("9.100.0"), checked["app"], []).kind == "none", "checked is quiet")
    # The same title, open or closed, or a newer one: nothing.
    for state in ("OPEN", "CLOSED"):
        seen = [Issue(7, "Claude app 9.200.1: verify formats", state)]
        check(plan(APP, app, set(), seen).kind == "none", f"seen {state}")
    check(plan(APP, app, set(), [Issue(8, "Claude app 9.300.0: verify formats", "CLOSED")]).kind == "none",
          "a newer issue covers an older feed answer")
    # Another product's issue doesn't count.
    check(plan(APP, app, set(), [Issue(9, "Claude Code 9.200.1: verify formats", "OPEN")]).kind == "create",
          "products kept apart")
    # An older one still open: renamed, commented, no second issue.
    issues = [Issue(3, "Claude Code 3.0.3: verify formats", "CLOSED"),
              Issue(5, "Claude Code 3.0.6: verify formats", "OPEN"),
              Issue(4, "Claude Code 3.0.4: verify formats", "OPEN")]
    step = plan(CODE, code, set(), issues)
    check(step.kind == "rename" and step.number == 5 and step.title == "Claude Code 3.0.7: verify formats"
          and "3.0.6" in step.comment and "3.0.7" in step.comment, f"rename {step}")
    # Only older closed issues: a new one.
    check(plan(CODE, code, set(), issues[:1]).kind == "create", "closed older opens a new one")

    # The run: one step per product; a source that's down is a warning only.
    said: list[str] = []
    applied: list[Plan] = []
    steps = run(ok_fetch, manifest, [], applied.append, said.append)
    check([s.kind for s in steps] == ["create", "create"] and len(applied) == 2, f"run {steps}")

    def half_down(url: str) -> bytes:
        if url == APP.url:
            raise OSError("offline")
        return fixture("npm-malformed.json")

    said.clear()
    applied.clear()
    steps = run(half_down, manifest, [], applied.append, said.append)
    check(not steps and not applied and sum(s.startswith("::warning::") for s in said) == 2, f"down warns {said}")

    def refuse(step: Plan) -> None:
        raise RuntimeError("no permission")

    said.clear()
    steps = run(ok_fetch, manifest, [], refuse, said.append)
    check(not steps and sum(s.startswith("::warning::") for s in said) == 2, "a failed write warns")
    # The dry-run words.
    check(describe(plan(APP, app, set(), [])).startswith("--- would open: Claude app 9.200.1"), "dry words")

    for failure in failures:
        print(f"claude_version_watch selftest FAILED: {failure}", file=sys.stderr)
    if not failures:
        print("claude_version_watch selftest: ok")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
