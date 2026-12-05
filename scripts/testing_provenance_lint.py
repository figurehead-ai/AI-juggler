#!/usr/bin/env python3
"""No UI or guide text says how, where or whether something was tested
(D-168), nor labels words as AI's (D-172).

D-168 (the maintainer, 2026-12-03): Nightly and Beta users know the app
is still being finished; a line such as "Tested on sample work, not on
real messages yet" or "not tested with AI Juggler yet" reads as fine
print and costs their confidence. Words that describe the thing itself
stay ("This is wrong", "estimate", "as of …", "not measured yet", a
plain Beta tag, real errors and limits). What isn't ready stays hidden or
behind Beta (D-127) without saying why.

D-172 (the maintainer, 2026-12-04): Bot is a bot and AI Juggler manages
AI agents, so every Bot answer, report, feed summary and digest line is
AI's by what it is: no text says "Written by AI" or "AI-written" (any
case), nor that words are "tagged AI" or carry an "AI tag". The model is
named as plain information instead.

One name for Apple's model (the coordinator's eye check, 2026-12-04):
"Apple's on-device model", or "Apple on-device" where room is short
(Bot's header, from the engine's `short_name`). Fails on the other names
it had: "Apple's built-in AI", "Apple's built-in model", "built-in Apple
AI", "Apple's AI", "Apple AI", "Apple's model", "this Mac's built-in AI";
and the UI's name (`machine-words.ts`) must be the built-in model list's
and its short name the engine's.

Fails on "tested" / "untested", "sample work" or "real messages" (any
case, as whole words: `not_tested`, `isTested` and "attested" are not
hits), on a test's method in a model note ("blind checks", "blind
pairs", "preferred … in 81 %"), and on a line saying lines are checked by
tests (J38, 0.5.5: Privacy's "Every line here is checked by the tests
named under it…", the guide's "Checked by [`a_test`](…)", "each line
names the tests that check it"), in text a user reads:

  ui/src/**/*.ts, *.tsx   string literals (quotes and template text) and
                          JSX text; comments are skipped, and so is a
                          literal that is one lower-case identifier
                          (`"not_tested"`, a wire value or key, never
                          shown). Tests are skipped: *.test.*, and the
                          test/, tests/ and __tests__/ folders.
  ui/src/**/*.json        every string value, except documentation keys
                          (`about`, or a key starting with `_` or `$`).
                          The Privacy page's claims (ui/src/lib/trust-
                          claims.json) are covered as well: every line,
                          never its `tests` (each line's binding to the
                          tests that prove it, kept in code and checked by
                          crates/juggler-app/tests/trust.rs, never shown).
  docs/guide/*.md         every line outside fenced code.
  config/remote/{nightly,beta,stable}.json and the built-in model list
  (crates/juggler-app/src/features/ai/models/builtin.json): every string
                          value (the model notes the Models screen shows).
  config/remote/models-ledger.json and the recommendation fixture
  (crates/juggler-app/src/features/ai/models/fixtures/recommend-matrix.json):
                          the notes only (`note`, `*_note`), which the
                          channel files copy; the rest is the publisher's.

A real use (words about the user's own agents' tests, say) goes in
ALLOWED as ("path", "phrase") with its reason; a hit is allowed when its
text contains the phrase. Rust strings are checked by hand and by their
own tests (the switch table's and the model notes' words).

Usage: scripts/testing_provenance_lint.py [--selftest]
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORDS = re.compile(
    r"\b(?:un)?tested\b|\bsample work\b|\breal messages\b"
    # A test's method in a model note: "in 81 % of blind checks".
    r"|\bblind (?:checks?|pairs?|tests?)\b|\bpreferred\b[^.;\"]{0,40}?\bin \d+ ?%"
    # J38: lines said to be checked by tests, or the tests named.
    r"|\bchecked by (?:the |these |this )?(?:\d+ )?tests?\b|\bchecked by \[`|\btests? named\b"
    r"|\bnames? the tests?\b|\bthe tests? that (?:checks?|proves?)\b|\bwhose tests\b|\btests run on every change\b",
    re.IGNORECASE,
)
# D-172: words labelled as AI's.
# "Summary by <model>", "Lines by <model>" and "Written by <model>" say the
# same (the model is named as plain information). "Written by " that ends a
# piece is a template's "Written by ${model}"; a person's name after it (a
# task's author) is allowed by path in ALLOWED.
AI_LABEL = re.compile(
    r"\bwritten by ai\b|\bai-written\b|\bsummary by\b|\blines by\b|\btagged ai\b|\bai tag\b"
    r"|\bwritten by(?=\s*$|\s+(?:apple|qwen|gemma|granite|nemotron|llama|mistral|phi|gpt|claude|gemini"
    r"|deepseek|the (?:local |on-device )?model|a (?:local |on-device )?model|this mac)\b)",
    re.IGNORECASE,
)
# One name for Apple's model: "Apple's on-device model" (short: "Apple
# on-device"). Either apostrophe.
APPLE_NAME = re.compile(
    r"\bApple['’]s built-in\b|\bbuilt-in (?:Apple )?AI\b|\bApple['’]s (?:AI|model)\b|\bApple AI\b|\bApple['’]s on device\b",
)
RULES = (
    (WORDS, "D-168: no UI or guide text says how, where or whether something was tested"),
    (AI_LABEL, "D-172: no \"Written by AI\", \"Written by <model>\", \"Lines by\", \"AI-written\", \"Summary by\" or \"tagged AI\" label; name the model as plain information"),
    (APPLE_NAME, "one name: \"Apple's on-device model\" (or \"Apple on-device\" where room is short)"),
)
IDENTIFIER = re.compile(r"^[a-z][a-z0-9_]*$")
# J38: the Privacy page's claims; each line's `tests` are its binding in
# code, never shown, so they aren't read as text.
TRUST_CLAIMS = "ui/src/lib/trust-claims.json"
HIDDEN_KEYS = {TRUST_CLAIMS: {"tests"}}
TEST_DIRS = {"test", "tests", "__tests__"}
REMOTE_FILES = (
    "config/remote/nightly.json",
    "config/remote/beta.json",
    "config/remote/stable.json",
    "crates/juggler-app/src/features/ai/models/builtin.json",
)
# Only their notes are read: the channel files copy them.
NOTE_FILES = (
    "config/remote/models-ledger.json",
    "crates/juggler-app/src/features/ai/models/fixtures/recommend-matrix.json",
)

# (path relative to the repo, phrase the hit's text contains): the reason.
ALLOWED: dict[tuple[str, str], str] = {
    ("ui/src/pages/tasks/TaskView.tsx", "Written by"): (
        "a task's author (the agent or person who wrote the task, from its file), not a model's label"
    ),
}

# ------------------------------------------------------------------ lexing


def _regex_may_start(text: str, i: int) -> bool:
    """Whether a `/` at `i` starts a regex literal (by what precedes it)."""
    j = i - 1
    while j >= 0 and text[j] in " \t\r\n":
        j -= 1
    if j < 0:
        return True
    # Never after `<` or `>`: in TSX, `</p>` closes a tag.
    if text[j] in "(,=:[!&|?{};+-*%~^":
        return True
    word = re.search(r"([A-Za-z_$][\w$]*)$", text[max(0, j - 16) : j + 1])
    return bool(word and word.group(1) in {"return", "typeof", "case", "in", "of", "void", "delete", "throw", "new"})


def lex(text: str) -> tuple[list[tuple[int, str]], str]:
    """The string literals' text with their lines, and the code with every
    comment and literal blanked (newlines kept), for the JSX pass."""
    strings: list[tuple[int, str]] = []
    code: list[str] = []
    i, n = 0, len(text)
    line = 1
    # Template literal nesting: each entry is the brace depth at which the
    # `${` opened, so its `}` returns to the template's text.
    templates: list[int] = []
    depth = 0

    def blank(segment: str) -> None:
        code.append("".join("\n" if c == "\n" else " " for c in segment))

    def template_text(start: int) -> int:
        """Reads template text from `start` (after a backtick or a `}`) to
        its end or the next `${`; returns the index after it."""
        nonlocal line
        j = start
        buf: list[str] = []
        first = line
        while j < n:
            c = text[j]
            if c == "\\" and j + 1 < n:
                buf.append(text[j + 1])
                j += 2
                continue
            if c == "`":
                strings.append((first, "".join(buf)))
                line += text.count("\n", start, j + 1)
                return j + 1
            if c == "$" and j + 1 < n and text[j + 1] == "{":
                strings.append((first, "".join(buf)))
                line += text.count("\n", start, j + 2)
                templates.append(depth)
                return j + 2
            buf.append(c)
            j += 1
        strings.append((first, "".join(buf)))
        line += text.count("\n", start, n)
        return n

    while i < n:
        c = text[i]
        two = text[i : i + 2]
        if two == "//":
            end = text.find("\n", i)
            end = n if end < 0 else end
            blank(text[i:end])
            i = end
        elif two == "/*":
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            blank(text[i:end])
            line += text.count("\n", i, end)
            i = end
        elif c in "'\"":
            j = i + 1
            buf: list[str] = []
            while j < n and text[j] != c and text[j] != "\n":
                if text[j] == "\\" and j + 1 < n:
                    buf.append(text[j + 1])
                    j += 2
                    continue
                buf.append(text[j])
                j += 1
            strings.append((line, "".join(buf)))
            # An apostrophe in JSX text opens no string: it ends at the
            # line's end, and the newline stays for the line count.
            end = j + 1 if j < n and text[j] == c else j
            blank(text[i:end])
            i = end
        elif c == "`":
            end = template_text(i + 1)
            blank(text[i:end])
            i = end
        elif c == "}" and templates and templates[-1] == depth:
            templates.pop()
            end = template_text(i + 1)
            blank(text[i:end])
            i = end
        elif c == "/" and _regex_may_start(text, i):
            j = i + 1
            in_class = False
            while j < n and text[j] != "\n":
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == "[":
                    in_class = True
                elif text[j] == "]":
                    in_class = False
                elif text[j] == "/" and not in_class:
                    break
                j += 1
            end = j + 1 if j < n and text[j] == "/" else j
            blank(text[i:end])
            i = end
        else:
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
            elif c == "\n":
                line += 1
            code.append(c)
            i += 1
    return strings, "".join(code)


# Prose has "; " mid-line; a statement ends its line with one.
CODE_LIKE = re.compile(r";\s*$|=>|==|&&|\|\||\bconst\b|\blet\b|\breturn\b|\bimport\b|\bexport\b|[A-Za-z_$][\w$]*\s*\(|\.[a-z]\w*")


def jsx_text(code: str) -> list[tuple[int, str]]:
    """Text after a tag's `>` or an expression's `}` up to the next `<` or
    `{` (JSX text), each line that doesn't read as code."""
    found: list[tuple[int, str]] = []
    for match in re.finditer(r"(?:(?<![=>-])>|\})([^<>{}]+)", code):
        start_line = code.count("\n", 0, match.start(1)) + 1
        for k, part in enumerate(match.group(1).split("\n")):
            if part.strip() and not CODE_LIKE.search(part):
                found.append((start_line + k, part.strip()))
    return found


def is_note(key: str) -> bool:
    return key == "note" or key.endswith("_note")


def json_strings(value: object, key: str = "", notes_only: bool = False, hidden: frozenset[str] = frozenset()) -> list[str]:
    if key in hidden:
        return []
    if isinstance(value, str):
        if notes_only and not is_note(key):
            return []
        return [] if key == "about" or key[:1] in {"_", "$"} else [value]
    if isinstance(value, list):
        return [s for item in value for s in json_strings(item, key, notes_only, hidden)]
    if isinstance(value, dict):
        return [s for k, v in value.items() for s in json_strings(v, str(k), notes_only, hidden)]
    return []


# ------------------------------------------------------------------ scanning


def hits_in(path: str, text: str, words: re.Pattern[str] = WORDS) -> list[tuple[int, str]]:
    """(line, text) for each piece of user-facing text that says `words`."""
    pieces: list[tuple[int, str]] = []
    if path.endswith((".ts", ".tsx")):
        strings, code = lex(text)
        pieces = [(ln, s) for ln, s in strings if not IDENTIFIER.match(s.strip())]
        if path.endswith(".tsx"):
            pieces += jsx_text(code)
    elif path.endswith(".json"):
        try:
            data = json.loads(text)
        except ValueError:
            return [(0, "not valid JSON")]
        for s in json_strings(data, notes_only=path in NOTE_FILES, hidden=frozenset(HIDDEN_KEYS.get(path, ()))):
            if words.search(s):
                ln = next((k + 1 for k, row in enumerate(text.splitlines()) if s[:40] in row), 0)
                pieces.append((ln, s))
    elif path.endswith(".md"):
        fenced = False
        for k, row in enumerate(text.splitlines(), 1):
            if row.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if not fenced:
                pieces.append((k, row))
    found = []
    for ln, piece in pieces:
        if not words.search(piece):
            continue
        if any(p == path and phrase in piece for (p, phrase) in ALLOWED):
            continue
        found.append((ln, piece))
    return found


def is_test(rel: str) -> bool:
    parts = rel.split("/")
    return ".test." in parts[-1] or any(part in TEST_DIRS for part in parts[:-1])


def scanned(root: Path) -> list[str]:
    files: list[str] = []
    ui = root / "ui" / "src"
    if ui.is_dir():
        for path in sorted(ui.rglob("*")):
            rel = path.relative_to(root).as_posix()
            if path.suffix in {".ts", ".tsx", ".json"} and path.is_file() and not is_test(rel):
                files.append(rel)
    guide = root / "docs" / "guide"
    if guide.is_dir():
        files += [p.relative_to(root).as_posix() for p in sorted(guide.glob("*.md"))]
    files += [rel for rel in REMOTE_FILES + NOTE_FILES if (root / rel).is_file()]
    return files


def scan(root: Path) -> list[str]:
    out = []
    for rel in scanned(root):
        text = (root / rel).read_text(encoding="utf-8")
        for words, why in RULES:
            for ln, piece in hits_in(rel, text, words):
                out.append(f"{rel}:{ln}: {piece.strip()[:140]} ({why})")
    return out


MACHINE_WORDS = "ui/src/lib/machine-words.ts"
BUILTIN = "crates/juggler-app/src/features/ai/models/builtin.json"
ENGINE_NAMES = "crates/juggler-app/src/features/ai/models/mod.rs"


def one_name(root: Path) -> list[str]:
    """The UI's name for Apple's model is the built-in list's (where the
    engine's display name and every model name come from), and its short
    name the engine's (Bot's header)."""
    words = (root / MACHINE_WORDS).read_text(encoding="utf-8")
    full = re.search(r'export const SYSTEM_MODEL = "([^"]+)"', words)
    short = re.search(r'export const SYSTEM_MODEL_SHORT = "([^"]+)"', words)
    if not full or not short:
        return [f"{MACHINE_WORDS}: SYSTEM_MODEL and SYSTEM_MODEL_SHORT, Apple's model's one name, not found"]
    out = []
    items = json.loads((root / BUILTIN).read_text(encoding="utf-8")).get("items", [])
    listed = next((item.get("name") for item in items if item.get("id") == "apple-on-device"), None)
    if listed != full.group(1):
        out.append(f"{BUILTIN}: Apple's model is named {listed!r}, the UI's words {full.group(1)!r}: one name")
    if f'Engine::AppleBuiltin => "{short.group(1)}"' not in (root / ENGINE_NAMES).read_text(encoding="utf-8"):
        out.append(f"{ENGINE_NAMES}: the engine's short name for Apple's model isn't the UI's {short.group(1)!r}")
    return out


def stale_allowed(root: Path) -> list[str]:
    """Allowlist entries whose phrase is no longer in their file."""
    stale = []
    for (path, phrase), _reason in ALLOWED.items():
        file = root / path
        if not file.is_file() or phrase not in file.read_text(encoding="utf-8"):
            stale.append(f"{path}: {phrase!r}")
    return stale


# ------------------------------------------------------------------ selftest


def selftest() -> int:
    bad = [
        ("a.ts", 'export const W = { made: "Tested on sample work, not on real messages yet." };'),
        ("a.ts", "const line = `${name} ${v} is out; not tested with AI Juggler yet.`;"),
        ("a.ts", "const f = (n: number) => `Passed ${n} checks, untested elsewhere`;"),
        ("a.ts", 'const LABEL = "Tested";'),
        ("a.ts", "const x = `${a ? `nested ${b} TESTED` : ''}`;"),
        ("a.tsx", "<p>\n  A switch is tested once its checks pass.\n</p>"),
        ("a.tsx", "<span>{ok ? \"Tested ✓\" : \"Beta\"}</span>"),
        ("a.tsx", "<p>\n  {n} ready.{\" \"}\n  A switch is tested once it carries.\n</p>"),
        ("a.tsx", "<p>\n  It carries; only tested switches are offered\n</p>"),
        ("a.json", '{"notes": ["Built from the facts; no misses on sample work."]}'),
        ("a.md", "The figures come from our tests on real messages."),
        ("a.ts", 'const re = /x/; const s = "these were tested";'),
        # D-168: a test's method in a model note (the 0.5.5 baseline round's finds).
        ("a.json", '{"review_note": "Preferred over the plain review in 81 % of blind checks; about 1 in 7 had a wrong detail."}'),
        ("a.json", '{"feed_note": "Preferred in 69 % of blind checks; about 1 line in 5 got something wrong."}'),
        ("a.ts", 'v("chat", "beta", "Answers in about half a second; preferred in 76 % of blind checks.");'),
        ("a.md", "In blind pairs the model's version won."),
        ("a.json", '{"chat_note": "Preferred over the plain answer in 89%."}'),
        (NOTE_FILES[0], '{"models": [{"jobs": {"feed": {"note": "Preferred in 69 % of blind checks."}}}]}'),
        # J38 (0.5.5): the Privacy page's and the guide's lines about tests.
        (TRUST_CLAIMS, '{"checked": "Every line here is checked by the tests named under it, on every change to AI Juggler. A line without a test can\'t be added.", "groups": []}'),
        (TRUST_CLAIMS, '{"groups": [{"claims": [{"text": "It reads only your files, checked by these 3 tests.", "tests": ["crates/a.rs::x"]}]}]}'),
        ("a.tsx", '<PaneSection footer="All of it on this computer. Every line below names the tests that check it." />'),
        ("a.tsx", "<span>{n === 1 ? \"Checked by this test:\" : `Checked by these ${n} tests:`}</span>"),
        ("a.md", "  <sub>Checked by [`no_sign_in_file_is_read`](../../crates/juggler-app/tests/no_bare_tools.rs).</sub>"),
        ("a.md", "This page says it, and each line names the tests that check it. Those tests run on every change to AI Juggler."),
        ("a.md", "- [What AI Juggler touches](trust.md): what it never does, each line checked by tests."),
        ("a.md", "A line whose tests are gone fails the build."),
    ]
    good = [
        ("a.ts", "// The tested models: a comment, never shown.\nconst a = 1;"),
        ("a.ts", "/* Pure, so it is unit-tested. */ export const b = 2;"),
        ("a.ts", 'type V = "ships" | "not_tested"; const k = "untested";'),
        ("a.ts", 'const c = "attested and contested"; const isTested = true;'),
        ("a.tsx", "const tested = rows.filter((row) => row.ok).length;\nreturn <p>{tested} ready</p>;"),
        ("a.tsx", "const n = a > b ? tested(c) : 0;"),
        ("a.ts", 'const W = { stable: "The steadiest releases, for everyday work." };'),
        ("a.json", '{"about": "Both are tested against these cases.", "x": "fine"}'),
        ("a.md", "Plain words.\n```\nthe tests are tested here\n```"),
        ("a.ts", "const re = /tested/i; const s = 'ok';"),
        # The notes as rewritten: what the model is like, not how it was tested.
        ("a.json", '{"review_note": "Usually better than the plain review; about 1 in 7 has a wrong detail."}'),
        ("a.json", '{"chat_note": "Answers in about half a second; usually better than the plain answer; rarely has a wrong detail."}'),
        ("a.ts", 'const pick = "the preferred model for this Mac, 8 GB or more";'),
        ("a.json", '{"about": "Blind checks preferred it in 81 % of pairs."}'),
        (NOTE_FILES[0], '{"statement": "Blind preference is round 3\'s, not a fresh blind check.", "models": [{"jobs": {"feed": {"note": "Often better than the plain line."}}}]}'),
        # J38: a claim's tests are its binding, never shown; the user's own
        # agents' tests and a check by the app itself are words about them.
        (TRUST_CLAIMS, '{"groups": [{"claims": [{"text": "It never reads your keys.", "tests": ["crates/a.rs::checked_by_the_tests_named", "ui/src/a.test.tsx::the tests that check it"]}]}]}'),
        ("a.ts", 'const done = " finished with its tests passing";'),
        ("a.md", "What finished and how its tests went, in one line."),
        ("a.ts", 'const line = "A picture by its reference, checked by the backend.";'),
        ("a.md", "It stops it only once it has checked it is the same process it saw."),
    ]
    failed = []
    for path, text in bad:
        if not hits_in(path, text):
            failed.append(f"missed: {path}: {text!r}")
    for path, text in good:
        if hits_in(path, text):
            failed.append(f"false hit: {path}: {text!r} -> {hits_in(path, text)}")
    label_bad = [
        ("a.ts", 'export const W = { written: "Written by AI" };'),
        ("a.ts", "const by = (m: string) => `Written by AI with ${m}`;"),
        ("a.tsx", "<p>\n  An AI-written summary of the turn.\n</p>"),
        ("a.json", '{"label": "written by AI"}'),
        ("a.md", "A report is tagged **Written by AI**."),
        ("a.ts", "export const summaryBy = (model: string): string => `Summary by ${model}`;"),
        ("a.tsx", "<p>\n  Summary by Apple's on-device model\n</p>"),
        # The 0.5.5 eye check: the Models legend's tag.
        ("a.ts", "export const J = { legend: `What they write is tagged AI, with This is wrong beside it.` };"),
        ("a.md", "Every line carries an AI tag."),
        # The 0.5.5 round: the model as a label, in any of its words.
        ("a.ts", 'const made = (m: string) => `Written by ${m}, on this Mac.`;'),
        ("a.ts", "export const R = { aiBy: (m: string) => `Lines by ${m}` };"),
        ("a.tsx", "<p>\n  Written by Apple's on-device model\n</p>"),
        ("a.md", "Each line is written by the on-device model."),
        ("a.json", '{"tip": "Lines by Qwen 3"}'),
    ]
    label_good = [
        ("a.ts", '// D-172: no "Written by AI" label (a comment).\nconst a = 1;'),
        ("a.ts", 'const made = (m: string) => `${m}, on this Mac.`;'),
        ("a.ts", 'const n = "Apple’s on-device model";'),
        ("a.md", "Notes written by you stay on this Mac."),
        ("a.ts", 'const w = "written byte by byte";'),
        ("a.md", "The model that wrote it is named in its details."),
        ("a.ts", "const line = `${model}, on this Mac`;"),
        ("a.ts", "// D-172: no \"Summary by\" (a comment).\nconst b = 2;"),
        ("a.ts", "export const J = { legend: `Mark a line that's wrong with This is wrong; your marks stay on this Mac.` };"),
        ("a.ts", 'const t = "Tagged items stay"; const ai = "AI Juggler";'),
    ]
    for path, text in label_bad:
        if not hits_in(path, text, AI_LABEL):
            failed.append(f"missed label: {path}: {text!r}")
    for path, text in label_good:
        if hits_in(path, text, AI_LABEL):
            failed.append(f"false label hit: {path}: {text!r}")
    name_bad = [
        ("a.ts", 'const APPLE_NAME = "Apple’s built-in AI";'),
        ("a.ts", 'const x = { unread: "Only Apple\'s built-in model shows until it reads the list." };'),
        ("a.ts", "const t = `Use ${THIS}’s built-in AI`;"),
        ("a.ts", "const l = `your Mac’s built-in Apple AI for summaries`;"),
        ("a.ts", 'const adopt = "Use Apple’s AI";'),
        ("a.json", '{"model_name": "Apple\'s model"}'),
        ("a.md", "Apple's model needs what macOS needs."),
        ("a.tsx", "<p>\n  Apple's built-in AI is off.\n</p>"),
    ]
    name_good = [
        ("a.ts", 'const n = "Apple’s on-device model"; const s = "Apple on-device";'),
        ("a.json", '{"name": "Apple\'s on-device model"}'),
        ("a.md", "With Apple Intelligence on, AI Juggler uses Apple's on-device model."),
        ("a.ts", "// Apple's built-in AI (a comment).\nconst c = 3;"),
        ("a.ts", 'const off = "Apple Intelligence is off"; const chip = "Apple silicon";'),
    ]
    for path, text in name_bad:
        if not hits_in(path, text, APPLE_NAME):
            failed.append(f"missed name: {path}: {text!r}")
    for path, text in name_good:
        if hits_in(path, text, APPLE_NAME):
            failed.append(f"false name hit: {path}: {text!r}")
    ALLOWED[("a.ts", "no test run mentioned")] = "selftest"
    if hits_in("a.ts", 'const why = "untested: no test run mentioned";'):
        failed.append("an allowed phrase was flagged")
    del ALLOWED[("a.ts", "no test run mentioned")]
    for line in failed:
        print(f"FAIL: {line}")
    print(f"testing_provenance_lint selftest: {'ok' if not failed else f'{len(failed)} failed'} ({len(bad) + len(label_bad) + len(name_bad)} bad, {len(good) + len(label_good) + len(name_good)} good samples)")
    return 1 if failed else 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    found = scan(ROOT) + one_name(ROOT)
    stale = stale_allowed(ROOT)
    for site in found:
        print(site)
    for entry in stale:
        print(f"stale allowlist entry: {entry}")
    if found or stale:
        return 1
    print(f"testing_provenance_lint: no testing provenance and no AI label in {len(scanned(ROOT))} UI, guide and model-note files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
