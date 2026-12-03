#!/usr/bin/env python3
"""0.5.5 J20: no list that can grow is drawn whole (docs/design/growing-lists.md §5.5).

The maintainer (J20): "you don't want to be loading it all and running
and bleeding memory". A list read a page at a time that then keeps and
mounts every row it read grows until the window is slow or the app is
killed. Every such list draws through `WindowedList` (the rows around the
view only, at most 10 pages kept); this lint keeps new ones from drawing
whole.

Fails: a `.tsx` file under `ui/src` (tests and previews excluded) that
renders JSX with `.map(` over an array that comes from a growing source,
followed through the file's own assignments (`const rows = list.items`,
`const { turns } = chat`, `useMemo(() => …)`, a setter fed from one).
The growing sources:

  paged       `usePagedList(…)` / `useWindowedPages(…)` and the hooks
              built on them (`usePoolMembers`, `useHeld`): their `items`.
  store       the stores whose lists grow: a conversation's turns
              (`useConversation`), Bot's thread (`useBot`), the Home
              feed (`useFeedStream`), Processes (`useProcessRows`),
              subagents (`useSubagentRows`).
  command     an IPC wrapper (`ui/src/lib/ipc`) of a command whose Rust
              type is a `Page<…>`, or whose `scripts/ipc_audit.allow`
              line is "TO PAGE" or pages "by its own cursor/keyset": the
              variable or state it fills.

A row drawn inside `WindowedList`'s `renderRow` is a parameter, never a
source, so mapping a row's own parts is fine.

`scripts/growing_list_lint.allow` lists `path:receiver` with why the list
stays small or the J20 row that converts it. It only shrinks: a line that
no longer matches anything fails too, so it leaves with its fix.

Usage: scripts/growing_list_lint.py [--selftest] [--print]
"""
from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ALLOW = ROOT / "scripts" / "growing_list_lint.allow"
IPC_ALLOW = ROOT / "scripts" / "ipc_audit.allow"

PAGED_HOOKS = ("usePagedList", "useWindowedPages", "usePoolMembers", "useHeld")
STORE_HOOKS = ("useConversation", "useBot", "useFeedStream", "useProcessRows", "useSubagentRows")
SEED_CALL = re.compile(r"\b(" + "|".join(PAGED_HOOKS + STORE_HOOKS) + r")\s*(?:<[^>()]*>)?\s*\(")
DECL = re.compile(r"\b(?:const|let|var)\s+(\{[^=]*?\}|\[[^=]*?\]|[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=(?!=|>)")
IDENT = re.compile(r"[A-Za-z_$][\w$]*")
SETTER = re.compile(r"\bset([A-Z][\w$]*)\s*\(")
STATE = re.compile(r"\bconst\s+\[\s*([A-Za-z_$][\w$]*)\s*,\s*(set[A-Z][\w$]*)\s*\]\s*=\s*useState")
MAP = re.compile(r"((?:[A-Za-z_$][\w$]*)(?:\??\.[A-Za-z_$][\w$]*|\[[^\]\n]*\])*)\s*\??\.(map|flatMap|forEach)\(")
CALL_CMD = re.compile(r"""\b(?:call|invoke)\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*\(\s*["'`]([a-z0-9_]+)["'`]""")
FN_DECL = re.compile(r"export\s+(?:async\s+)?function\s+([A-Za-z_$][\w$]*)\s*[<(]")
RUST_COMMAND = re.compile(r"#\[tauri::command[^\]]*\][^\n]*\n(?:\s*(?://[^\n]*|#\[[^\]\n]*\][^\n]*)\n)*\s*pub(?:\(crate\))?\s+(?:async\s+)?fn\s+(\w+)")
GROWS_LINE = re.compile(r"TO PAGE|own cursor|own keyset", re.IGNORECASE)
MAP_OR_EMPTY = re.compile(r"\(\s*([A-Za-z_$][\w$]*(?:\??\.[A-Za-z_$][\w$]*)*)\s*\?\?\s*\[\]\s*\)\s*\.(map|flatMap|forEach)\(")
# Lists that reach a file through its props, by name (the stores' and
# the messages pages' own lists, J20 §5.5's source list).
NAMED: dict[str, set[str]] = {
    "ui/src/pages/messages/ThreadView.tsx": {"messages"},
    "ui/src/components/ReplayDialog.tsx": {"turns"},
    "ui/src/components/bot/BotMemories.tsx": {"items"},
    "ui/src/screens/projects/ProjectsScreen.tsx": {"page"},
    "ui/src/components/HomeFeedAway.tsx": {"things"},
}


def strip_comments(text: str) -> str:
    """The code without `//` and `/* */` comments (strings kept)."""
    out = []
    i = 0
    quote = None
    while i < len(text):
        c = text[i]
        if quote:
            out.append(c)
            if c == "\\" and i + 1 < len(text):
                out.append(text[i + 1])
                i += 2
                continue
            if c == quote:
                quote = None
            i += 1
            continue
        if c in "\"'`":
            quote = c
            out.append(c)
            i += 1
            continue
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = len(text) if j < 0 else j
            continue
        if text.startswith("/*", i):
            j = text.find("*/", i + 2)
            out.append("\n" * text.count("\n", i, j if j >= 0 else len(text)))
            i = len(text) if j < 0 else j + 2
            continue
        out.append(c)
        i += 1
    return "".join(out)


def blank_strings(code: str) -> str:
    """`code` with each string's words blanked (its quotes and length
    kept): a word in a string never names a variable."""
    return re.sub(r""""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'""", lambda m: m.group(0)[0] + " " * (len(m.group(0)) - 2) + m.group(0)[-1], code)


def statement(text: str, start: int, limit: int = 1200) -> str:
    """From `start` to the end of its statement: a `;` or a line end at
    bracket depth 0 (or `limit` characters)."""
    depth = 0
    end = min(len(text), start + limit)
    for i in range(start, end):
        c = text[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth < 0:
                return text[start:i]
        elif depth == 0 and c in ";\n" and i > start and text[start:i].strip():
            # A line ending in an operator or an open arrow goes on.
            if c == "\n" and re.search(r"(=>|[=+\-*/?:&|,(])\s*$", text[start:i]):
                continue
            return text[start:i]
    return text[start:end]


def callback_is_jsx(text: str, at: int, each: bool = False) -> bool:
    """Does the `.map(` callback starting at `at` return JSX (a
    `.forEach(` one: push it)?"""
    if each:
        body = statement(text, at, 3000)
        return re.search(r"\.push\(\s*<", body) is not None
    arrow = text.find("=>", at, at + 300)
    if arrow < 0:
        return False
    rest = text[arrow + 2:].lstrip()
    if rest.startswith("<"):
        return True
    if rest.startswith("("):
        return rest[1:].lstrip().startswith("<")
    if rest.startswith("{"):
        depth = 0
        for i, c in enumerate(rest):
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return re.search(r"\breturn\s*\(?\s*<", rest[:i]) is not None
    return False


def names_in(pattern: str) -> list[str]:
    """The names a declaration binds (`a`, `{ a, b: c }`, `[a, b]`)."""
    if pattern[0] not in "{[":
        return [pattern]
    inner = pattern[1:-1]
    found = []
    for part in inner.split(","):
        part = part.strip().lstrip(".")
        if not part:
            continue
        target = part.split(":", 1)[1] if ":" in part else part
        target = target.split("=", 1)[0].strip()
        match = IDENT.match(target)
        if match:
            found.append(match.group(0))
    return found


def command_wrappers(root: Path) -> set[str]:
    """The `lib/ipc` functions that call a command whose list grows: a
    `Page<…>` answer, or an `ipc_audit.allow` line that pages it later."""
    growing: set[str] = set()
    src = root / "crates" / "juggler-app" / "src"
    if src.exists():
        for path in src.rglob("*.rs"):
            text = path.read_text(encoding="utf-8")
            for match in RUST_COMMAND.finditer(text):
                head = text[match.end(): text.find("{", match.end())]
                if re.search(r"->\s*(?:AppResult\s*<\s*)?(?:crate::paging::)?Page\s*<", head):
                    growing.add(match.group(1))
    allow = root / "scripts" / "ipc_audit.allow"
    if allow.exists():
        for line in allow.read_text(encoding="utf-8").splitlines():
            parts = line.split("#", 1)
            if len(parts) == 2 and parts[0].split()[:1] == ["unbounded"] and GROWS_LINE.search(parts[1]):
                growing.add(parts[0].split()[1])
    wrappers: set[str] = set()
    ipc = root / "ui" / "src" / "lib" / "ipc"
    if ipc.exists():
        for path in ipc.glob("*.ts"):
            text = path.read_text(encoding="utf-8")
            fns = [(m.start(), m.group(1)) for m in FN_DECL.finditer(text)]
            for call in CALL_CMD.finditer(text):
                if call.group(1) not in growing:
                    continue
                owner = [name for at, name in fns if at < call.start()]
                if owner:
                    wrappers.add(owner[-1])
    return wrappers


def findings(text: str, wrappers: set[str], named: set[str] | None = None) -> list[tuple[int, str]]:
    """(line, receiver) for each JSX `.map(` over a growing source."""
    code = blank_strings(strip_comments(text))
    tainted: set[str] = set(named or ())
    states = {setter: name for name, setter in STATE.findall(code)}
    wrapper_call = re.compile(r"\b(" + "|".join(map(re.escape, sorted(wrappers))) + r")\s*\(") if wrappers else None
    decls = [(m, statement(code, m.end())) for m in DECL.finditer(code)]
    # Seeds: a declaration whose value calls a growing hook or wrapper.
    for match, value in decls:
        if SEED_CALL.search(value) or (wrapper_call and wrapper_call.search(value)):
            tainted.update(names_in(match.group(1)))
    # A wrapper's answer handed to a setter fills that state.
    if wrapper_call and wrapper_call.search(code):
        # The file reads a growing command: what it sets from an answer
        # (a `.then(` callback, after an `await`) holds that list.
        for answer in re.finditer(r"\.then\(|\bawait\b", code):
            for setter in SETTER.finditer(statement(code, answer.end(), 600)):
                name = states.get("set" + setter.group(1))
                if name:
                    tainted.add(name)
        for setter in SETTER.finditer(code):
            name = states.get("set" + setter.group(1))
            if name and wrapper_call.search(statement(code, setter.end(), 600)):
                tainted.add(name)
    # Followed through the file's own assignments and setters.
    for _ in range(8):
        before = len(tainted)
        pattern = re.compile(r"(?<![\w$.])(" + "|".join(map(re.escape, sorted(tainted))) + r")\b") if tainted else None
        if pattern is None:
            break
        for match, value in decls:
            if pattern.search(value):
                tainted.update(names_in(match.group(1)))
        for setter in SETTER.finditer(code):
            name = states.get("set" + setter.group(1))
            if name and name not in tainted and pattern.search(statement(code, setter.end(), 600)):
                tainted.add(name)
        if len(tainted) == before:
            break
    hits = []
    for match in [*MAP.finditer(code), *MAP_OR_EMPTY.finditer(code)]:
        receiver = match.group(1)
        root_name = IDENT.match(receiver).group(0)
        if root_name not in tainted or not callback_is_jsx(code, match.end(), match.group(2) == "forEach"):
            continue
        hits.append((code.count("\n", 0, match.start()) + 1, receiver))
    return sorted(set(hits))


def scan(root: Path) -> dict[str, list[tuple[int, str]]]:
    ui = root / "ui" / "src"
    wrappers = command_wrappers(root)
    out: dict[str, list[tuple[int, str]]] = {}
    for path in sorted(ui.rglob("*.tsx")):
        rel = path.relative_to(root).as_posix()
        if ".test." in rel or ".spec." in rel or "/preview/" in rel or "/test-kit" in rel:
            continue
        hits = findings(path.read_text(encoding="utf-8"), wrappers, NAMED.get(rel))
        if hits:
            out[rel] = hits
    return out


def allowed(allow: Path) -> dict[str, str]:
    entries: dict[str, str] = {}
    if allow.exists():
        for raw in allow.read_text(encoding="utf-8").splitlines():
            line, _, why = raw.partition("#")
            line = line.strip()
            if not line:
                continue
            if not why.strip():
                entries[line] = ""
            else:
                entries[line] = why.strip()
    return entries


def check(root: Path, allow: Path) -> list[str]:
    found = scan(root)
    listed = allowed(allow)
    problems = []
    seen: set[str] = set()
    for rel, hits in found.items():
        for line, receiver in hits:
            key = f"{rel}:{receiver}"
            seen.add(key)
            if key not in listed:
                problems.append(f"{rel}:{line}: `{receiver}.map(…)` draws a list that can grow whole — draw it through WindowedList (useWindowedPages), or list `{key}` in scripts/growing_list_lint.allow with why it stays small")
    for key, why in sorted(listed.items()):
        if not why:
            problems.append(f"`{key}` is listed without its reason — add `# why` (the J20 row that converts it, or why it stays small)")
        if key not in seen:
            problems.append(f"`{key}` no longer draws a growing list (or is gone) — remove its line from scripts/growing_list_lint.allow (it only shrinks)")
    return problems


def selftest() -> int:
    bad = 0
    cases = [
        ("const list = usePagedList(key, read);\nreturn <ul>{list.items.map((row) => <li key={row.id}>{row.t}</li>)}</ul>;", ["list.items"]),
        ("const { state: chat } = useConversation({ source, visible });\nconst turns = chat.turns;\nreturn <ol>{turns.map((turn) => (\n  <Turn key={turn.id} turn={turn} />\n))}</ol>;", ["turns"]),
        ("const bot = useBot();\nconst shown = useMemo(() => bot.turns.filter(Boolean), [bot]);\nreturn <>{shown.map((t) => { const x = 1; return <p key={t.id}>{x}</p>; })}</>;", ["shown"]),
        ("const [rows, setRows] = useState([]);\nuseEffect(() => { void portInventory().then((info) => setRows(info.rows)); }, []);\nreturn <ul>{rows.map((r) => <li key={r.port} />)}</ul>;", ["rows"]),
    ]
    good = [
        ("const list = useWindowedPages(key, read);\nreturn <WindowedList list={list} renderRow={(row) => <span>{row.tags.map((t) => <b key={t}>{t}</b>)}</span>} />;", []),
        ("const tabs = [\"a\", \"b\"];\nreturn <>{tabs.map((t) => <button key={t} />)}</>;", []),
        ("const list = usePagedList(key, read);\nconst count = list.items.length;\nconst ids = list.items.map((row) => row.id);\nreturn <p>{count}</p>;", []),
        ("// const list = usePagedList(key, read); list.items.map((r) => <li />)\nreturn null;", []),
    ]
    for text, want in cases + good:
        got = [receiver for _, receiver in findings(text, {"portInventory"})]
        if got != want:
            print(f"growing-list-lint selftest FAILED: {text[:60]!r}…: found {got}, wanted {want}")
            bad += 1
    # The allowlist: listed hits pass, an unlisted one fails, a stale line
    # fails, a line without its reason fails.
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "ui" / "src" / "lib" / "ipc").mkdir(parents=True)
        (root / "scripts").mkdir()
        (root / "ui" / "src" / "lib" / "ipc" / "ports.ts").write_text('export async function portInventory() {\n  return call("port_inventory");\n}\n')
        (root / "scripts" / "ipc_audit.allow").write_text("unbounded port_inventory  # TO PAGE: every listening port\n")
        (root / "ui" / "src" / "Ports.tsx").write_text(cases[3][0])
        (root / "ui" / "src" / "List.tsx").write_text(cases[0][0])
        allow = root / "scripts" / "growing_list_lint.allow"
        runs = [
            ("ui/src/Ports.tsx:rows  # J20 W16\nui/src/List.tsx:list.items  # J20 test\n", 0, "every hit listed with its reason passes"),
            ("ui/src/Ports.tsx:rows  # J20 W16\n", 1, "an unlisted hit fails"),
            ("ui/src/Ports.tsx:rows  # J20 W16\nui/src/List.tsx:list.items  # J20 test\nui/src/Gone.tsx:rows  # was here\n", 1, "a stale line fails"),
            ("ui/src/Ports.tsx:rows\nui/src/List.tsx:list.items  # J20 test\n", 1, "a line without its reason fails"),
        ]
        for text, want, what in runs:
            allow.write_text(text)
            got = check(root, allow)
            if len(got) != want:
                print(f"growing-list-lint selftest FAILED: {what}: {got}")
                bad += 1
    if bad:
        return 1
    print("growing-list-lint selftest: OK")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    if "--print" in sys.argv:
        for rel, hits in scan(ROOT).items():
            for line, receiver in hits:
                print(f"{rel}:{receiver}  # line {line}")
        return 0
    problems = check(ROOT, ALLOW)
    for problem in problems:
        print(f"growing-list-lint: {problem}")
    if problems:
        return 1
    print(f"growing-list-lint: OK ({len(allowed(ALLOW))} lists still drawn whole, each listed with its J20 row or why it stays small)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
