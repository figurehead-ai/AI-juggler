#!/usr/bin/env python3
"""AJ-E3872: flags guide pages that may have gone stale. It reports, never fails.

Bot answers "how do I…" from the bundled guide (docs/guide), so a page that
no longer matches the app misleads it. Three checks:

1. Settings paths: every "Settings › A › B" a page names must still be a
   pane or a section of Settings (ui/src/screens/settings: the panes' labels,
   the search index's titles, the panes' section titles). One that isn't is
   flagged: renamed or gone.
2. Code: the code a page covers (a `<!-- covers: path, path -->` line in the
   page, else the feature folder of the page's name) changed in commits after
   the page's own last commit. The page is flagged with how many, so whoever
   reads the report can check it still says what the code does.
3. Who started a session: a page never says "a session you start from AI
   Juggler", "AI Juggler's terminal" and the like (the maintainer's
   permanent rule: only Desktop apps and CLI apps, every session managed
   the same however it was started).

Usage: python3 scripts/guide_staleness.py [--quiet | --selftest]
(--quiet: flags only; --selftest: checks its own reading of a page)
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
GUIDE = ROOT / "docs" / "guide"
SETTINGS_UI = ROOT / "ui" / "src" / "screens" / "settings"
FEATURES = ROOT / "crates" / "juggler-app" / "src" / "features"
COVERS = re.compile(r"<!--\s*covers:\s*(.*?)\s*-->")
# Test files change no answer a page gives.
TESTS_ASIDE = [":(exclude,glob)**/*_tests.rs", ":(exclude,glob)**/tests/**", ":(exclude,glob)**/*.test.*"]
# Each segment is read up to the punctuation or the words that end it.
SEGMENT_END = re.compile(r"[.,;:()\[\]\n]")


def git(*args: str) -> str:
    done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=False)
    return done.stdout.strip()


def settings_names() -> set[str]:
    """Every name Settings shows: pane labels, section titles, index titles."""
    names: set[str] = set()
    sources = [*SETTINGS_UI.rglob("*.ts*"), *(ROOT / "ui" / "src" / "components").glob("*Settings*.tsx")]
    for path in sources:
        if ".test." in path.name:
            continue
        text = path.read_text(encoding="utf-8")
        names.update(re.findall(r'\blabel:\s*"([^"]+)"', text) if path.name == "panes.ts" else [])
        names.update(re.findall(r'\btitle:\s*"([^"]+)"', text))
        names.update(re.findall(r'\btitle="([^"]+)"', text))
        # A section's card title or a group's legend, written as text.
        names.update(re.findall(r"<CardTitle>([^<{]+)</CardTitle>", text))
        names.update(re.findall(r"<legend[^>]*>([^<{]+)</legend>", text))
        # A row's own label ("Run without a terminal (Beta)").
        names.update(re.findall(r'\blabel="([^"]+)"', text))
        # A group that opens and closes ("Terminal").
        names.update(re.findall(r'\bsummary="([^"]+)"', text))
    return {n.strip().lower() for n in names if n.strip()}


def settings_paths(text: str) -> list[list[str]]:
    """Each "Settings › A › B" the page names, as its segments."""
    plain = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text).replace("**", "")
    plain = re.sub(r"\s+", " ", plain)
    out = []
    # macOS's own System Settings is not AI Juggler's.
    for match in re.finditer(r"(?<!System )Settings((?:\s*›\s*[^›.,;:()\[\]]+)+)", plain):
        segments = []
        for raw in match.group(1).split("›")[1:]:
            segment = SEGMENT_END.split(raw, maxsplit=1)[0].strip()
            # A pane and its section are named in Settings; a third level
            # is a row's own label.
            if len(segments) == 2:
                break
            if segment:
                segments.append(segment)
            if SEGMENT_END.search(raw):
                break
        if segments:
            out.append(segments)
    return out


def unknown_segment(segment: str, names: set[str]) -> bool:
    """No Settings name starts the segment ("Notifications turns all…" is
    Notifications)."""
    said = segment.lower()
    return not any(
        said == n
        or said.startswith(n + " ")
        or said.startswith(n + "'")
        # A title with its subtitle ("Data: storage & retention").
        or n.startswith(said + ":")
        # Cut short by a sign the reading stops at ("Context packs &").
        or (len(said) >= 6 and n.startswith(said))
        for n in names
    )


# The maintainer's permanent rule: only Desktop apps and CLI apps, every
# session managed the same however it was started. A page never says who
# started a session, nor calls a terminal AI Juggler's (say what a session
# can do, by App kind, instead).
STARTED_BY = re.compile(
    r"AI\s+Juggler['’]s\s+(?:own\s+)?terminal"
    r"|started\s+(?:by|from|in)\s+AI\s+Juggler"
    r"|(?:session|sessions)\s+(?:you\s+start|AI\s+Juggler\s+(?:starts|started|runs|opened))"
    r"(?:\s+(?:from|in|with)\s+AI\s+Juggler)?"
    r"|AI\s+Juggler-started",
    re.IGNORECASE,
)


def started_by(text: str) -> list[str]:
    """Each phrase in `text` that says who started a session."""
    found = []
    for m in STARTED_BY.finditer(text):
        phrase = " ".join(m.group(0).split())
        # "a session you start there joins": any app's, in that project.
        if phrase.lower().startswith(("session you start", "sessions you start")) and "juggler" not in phrase.lower():
            continue
        found.append(phrase)
    return found


def covered(page: pathlib.Path, text: str) -> list[str]:
    found = COVERS.search(text)
    if found:
        return [p.strip() for p in found.group(1).split(",") if p.strip()]
    folder = FEATURES / page.stem.replace("-", "_")
    return [str(folder.relative_to(ROOT))] if folder.is_dir() else []


def selftest() -> int:
    names = {"notifications", "sessions", "keep work going", "context packs & handovers", "advanced"}
    page = (
        "Turn it off in **Settings › Notifications** turns all alerts off.\n"
        "Settings › Sessions › **Keep work going** › Restart sessions.\n"
        "In System Settings › General › Login Items, and [Settings ›\nAdvanced](settings-advanced.md).\n"
        "Settings › Sessions › Gone section; Settings › Switching › Context packs &\n"
    )
    paths = settings_paths(page)
    assert paths == [
        ["Notifications turns all alerts off"],
        ["Sessions", "Keep work going"],
        ["Advanced"],
        ["Sessions", "Gone section"],
        ["Switching", "Context packs &"],
    ], paths
    flagged = [s for p in paths for s in p if unknown_segment(s, names)]
    assert flagged == ["Gone section", "Switching"], flagged
    said = started_by(
        "A session in AI Juggler's own\nterminal. In AI Juggler’s terminal. A session you start from AI Juggler.\n"
        "Sessions AI Juggler starts. Open the Floor when AI Juggler starts. Any session you start there joins.\n"
    )
    assert said == [
        "AI Juggler's own terminal",
        "AI Juggler’s terminal",
        "session you start from AI Juggler",
        "Sessions AI Juggler starts",
    ], said
    print("guide-staleness selftest: OK")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    quiet = "--quiet" in sys.argv
    names = settings_names()
    flags: list[str] = []
    for page in sorted(GUIDE.glob("*.md")):
        text = page.read_text(encoding="utf-8")
        rel = str(page.relative_to(ROOT))
        for segments in settings_paths(text):
            for segment in segments:
                if unknown_segment(segment, names):
                    flags.append(f"{rel}: names Settings › {' › '.join(segments)}; no setting starts with “{segment}”")
                    break
        for phrase in started_by(text):
            flags.append(f"{rel}: says “{phrase}”; name what a session can do by App kind, never who started it")
        paths = covered(page, text)
        if not paths:
            continue
        page_commit = git("log", "-1", "--format=%H", "--", rel)
        if not page_commit:
            continue
        # What the code is now against what it was at the page's commit
        # (a merge that only sorts after the page changes nothing), its
        # tests aside (they change no answer the page gives).
        spec = [*paths, *TESTS_ASIDE]
        if subprocess.run(["git", "diff", "--quiet", page_commit, "HEAD", "--", *spec], cwd=ROOT, check=False).returncode == 0:
            continue
        since = git("rev-list", "--count", "--no-merges", f"{page_commit}..HEAD", "--", *spec)
        if since and since != "0":
            flags.append(f"{rel}: {', '.join(paths)} changed in {since} commit(s) after the page did")
    for line in flags:
        print(line)
    if not quiet:
        print(f"guide-staleness: {len(flags)} flag(s) to read (a report; it never fails)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
