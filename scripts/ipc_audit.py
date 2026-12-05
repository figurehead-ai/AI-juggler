#!/usr/bin/env python3
"""AJ-E2011 / ENGINEERING-GUIDE A3, T1, I3, I4: the IPC audit.

Reads the commands `juggler-app` registers (the `app_commands!` registry
in `lib.rs`, each line `Read|Write module::command,`; or a plain
`generate_handler![...]`), their definitions (`#[tauri::command]` functions under
`crates/juggler-app/src`) and every `invoke("…")` in the UI (non-test
code), then checks:

- every command the UI invokes is registered (no allowlist: a typo is a
  runtime failure);
- every registered command has a caller (I3);
- a command is `async` (T1): Tauri runs a sync command on the main
  thread, so any read there (storage, files, processes, a lock another
  thread holds) freezes the window (0.1.5 review: opening a page showed
  the spinning wheel). The only way past is `// ipc: main-thread (why)`
  just above it, with its reason, and a `main-thread` line in the
  allowlist (today: none);
- a command's list is bounded (0.1.5 review: Usage and History read
  hundreds of rows at once): one that returns a list that can grow
  (a `Vec`/map, itself or in the struct it returns) takes a
  `PageRequest` and answers a `Page` (`paging.rs`), or is listed under
  `unbounded` with why its list stays small;
- a command body is at most 40 lines (A3: thin commands);
- a command in `features/<feature>/` is named `<feature>_<verb>`, and every
  command has a verb after its feature (I4).

0.5.5 J20 (docs/design/growing-lists.md §5.5) adds three:

- a command whose `unbounded` line says it pages by "its own cursor" or
  "its own keyset" is debt: the line names the release that moves it onto
  `PageRequest` (`until 0.5.5`), and `--print` lists it;
- a command answering a `Page` is read past its first page: no UI caller
  passes only a literal first page (`page: null`, `{ cursor: null, … }`)
  unless its `first-page` line says why one page is all it shows;
- `PageRequest::limit()` (or `limit_or`) is the only way a command reads
  a limit: never `request.limit` raw (`raw-limit`).

The allow rules start from `scripts/ipc_audit.allow`, which only shrinks: a
listed command that now passes (or is gone) must leave the list.

Usage: ipc_audit.py [--print] [--selftest]
"""
from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ALLOW = ROOT / "scripts" / "ipc_audit.allow"
MAX_BODY = 40
RULES = ("uncalled", "sync", "main-thread", "unbounded", "long", "name", "first-page", "raw-limit")
OWN_CURSOR = re.compile(r"own (?:cursor|keyset)", re.IGNORECASE)
DEBT_UNTIL = re.compile(r"\buntil \d+\.\d+(?:\.\d+)?\b")
FIRST_PAGE = re.compile(r"\b(?:page|request|cursor)\s*:\s*null\b|^\s*null\s*$")
FN_DECL = re.compile(r"export\s+(?:async\s+)?function\s+([A-Za-z_$][\w$]*)\s*[<(]")
PAGE_PARAM = re.compile(r"\b(\w+)\s*:\s*&?(?:crate::paging::)?PageRequest\b")
LIST = re.compile(r"\b(?:Vec|BTreeMap|HashMap|BTreeSet|HashSet)\s*<")
STRUCT = re.compile(r"pub struct (\w+)(?:<[^>{]*>)?\s*\{")
PAGED = re.compile(r"^(?:AppResult\s*<\s*)?(?:crate::paging::)?Page\s*<")
# A `Page<…>` inside a struct: its rows are read a page at a time.
PAGE_OF = re.compile(r"\b(?:crate::paging::)?Page\s*<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>")
MARKER = re.compile(r"ipc: main-thread\s*\(([^)]+)\)")
COMMAND = re.compile(r"#\[tauri::command(?:\(([^)]*)\))?\][^\n]*\n((?:\s*(?://[^\n]*|#\[[^\]\n]*\][^\n]*)\n)*)\s*pub(?:\(crate\))?\s+(async\s+)?fn\s+(\w+)")
RENAME = re.compile(r'rename\s*=\s*"([a-z0-9_]+)"')
# AJ-E2019: lib/ipc calls through the typed `call("…")`; `transport.ts`'s
# own `invoke("…")` still counts. A type argument may nest one level
# (`invoke<Page<Row>>("…")`).
INVOKE = re.compile(r"""\b(?:invoke|call)\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*\(\s*["'`]([a-z0-9_]+)["'`]""")
HANDLER = re.compile(r"generate_handler!\[(.*?)\]", re.S)
# The registry (lib.rs `app_commands!`): one `Read|Write path::to::command,` a line.
REGISTRY = re.compile(r"^\s*(?:Read|Write)\s+((?:\w+::)*\w+),", re.M)


def registered(lib: str, renames: dict[str, str] | None = None) -> set[str]:
    if "macro_rules! app_commands" in lib:
        return {(renames or {}).get(path.split("::")[-1], path.split("::")[-1]) for path in REGISTRY.findall(lib)}
    match = HANDLER.search(lib)
    if not match:
        return set()
    names = set()
    for item in match.group(1).split(","):
        item = re.sub(r"//[^\n]*", "", item).strip()
        if item:
            fn = item.split("::")[-1]
            names.add((renames or {}).get(fn, fn))
    return names


def body_lines(text: str, start: int) -> int:
    """Lines from the fn's `{` to its closing `}` (brace counting)."""
    open_at = text.index("{", start)
    depth = 0
    for index in range(open_at, len(text)):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                return text.count("\n", open_at, index) - 1
    return 0


def definitions(src: Path) -> dict[str, dict]:
    found = {}
    for path in sorted(src.rglob("*.rs")):
        rel = path.relative_to(src).as_posix()
        if "/tests/" in f"/{rel}":
            continue
        text = path.read_text(encoding="utf-8")
        for match in COMMAND.finditer(text):
            rename = RENAME.search(match.group(1) or "")
            fn = match.group(4)
            above = text[max(0, match.start() - 400): match.start()].splitlines()[-3:]
            marks = [line for line in above + match.group(2).splitlines() if "ipc: main-thread" in line]
            found[rename.group(1) if rename else fn] = {
                "fn": fn,
                "file": rel,
                "async": bool(match.group(3)),
                "marker": bool(marks),
                "reason": next((m.group(1).strip() for line in marks if (m := MARKER.search(line))), ""),
                "lines": body_lines(text, match.end()),
                "returns": return_type(text, match.end()),
            }
    return found


def return_type(text: str, fn_at: int) -> str:
    """What the fn after `fn_at` returns (`()` when nothing)."""
    open_at = text.index("(", fn_at)
    depth = 0
    for index in range(open_at, len(text)):
        if text[index] == "(":
            depth += 1
        elif text[index] == ")":
            depth -= 1
            if depth == 0:
                head = text[index + 1: text.index("{", index)]
                return head.split("->", 1)[1].strip() if "->" in head else "()"
    return "()"


def struct_bodies(crates: Path) -> dict[str, str]:
    """Every `pub struct`'s fields, by name, across the workspace."""
    out: dict[str, str] = {}
    for path in sorted(crates.rglob("*.rs")):
        if "/tests/" in path.as_posix() or "/target/" in path.as_posix():
            continue
        text = path.read_text(encoding="utf-8")
        for match in STRUCT.finditer(text):
            end = text.find("\n}", match.end())
            out.setdefault(match.group(1), text[match.end(): end if end >= 0 else match.end()])
    return out


def grows(kind: str, structs: dict[str, str], depth: int = 2) -> bool:
    """Does `kind` (a return type, or a struct's fields) hold a list that
    can grow, other than a `Page`'s?"""
    kind = re.sub(r"//[^\n]*", "", kind).strip()
    if PAGED.search(kind):
        return False
    if LIST.search(kind):
        return True
    if depth == 0:
        return False
    # A `Page` is bounded wherever it sits (a struct holding one and the
    # page's own facts, like the Subagents tab's answer); so are its rows'
    # own small lists (a message's recipients), a page at a time.
    kind = PAGE_OF.sub("", kind)
    names = set(re.findall(r"\b([A-Z]\w+)\b", kind)) - {"AppResult", "Option", "String", "Result", "Page"}
    return any(grows(structs[name], structs, depth - 1) for name in names if name in structs)


def call_args(text: str, open_at: int) -> str:
    """The arguments of the call whose `(` is at `open_at`."""
    depth = 0
    for index in range(open_at, len(text)):
        if text[index] in "([{":
            depth += 1
        elif text[index] in ")]}":
            depth -= 1
            if depth == 0:
                return text[open_at + 1: index]
    return text[open_at + 1:]


def first_page_only(ui: Path, paged: set[str]) -> set[str]:
    """J20: the `Page` commands some UI caller reads only the first page
    of: a literal first page at the invoke, or to its `lib/ipc` wrapper."""
    found: set[str] = set()
    wrappers: dict[str, str] = {}
    files = [path for path in sorted(list(ui.rglob("*.ts")) + list(ui.rglob("*.tsx"))) if not any(mark in path.as_posix() for mark in (".test.", ".spec.", "/types/generated/", "/preview/"))]
    texts = {path: path.read_text(encoding="utf-8") for path in files}
    for path, text in texts.items():
        fns = [(m.start(), m.group(1)) for m in FN_DECL.finditer(text)]
        for match in INVOKE.finditer(text):
            name = match.group(1)
            if name not in paged:
                continue
            args = call_args(text, match.start() + match.group(0).rindex("("))
            rest = args.split(",", 1)[1] if "," in args else ""
            if FIRST_PAGE.search(rest):
                found.add(name)
            owner = [fn for at, fn in fns if at < match.start()]
            if owner and "/lib/ipc/" in path.as_posix():
                wrappers[owner[-1]] = name
    for text in texts.values():
        for wrapper, name in wrappers.items():
            # A call, not the wrapper's own declaration (its default page).
            for match in re.finditer(r"(?<![\w$.])(?<!function )" + re.escape(wrapper) + r"\s*\(", text):
                if re.search(r"\bcursor\s*:\s*null\b", call_args(text, match.end() - 1)):
                    found.add(name)
    return found


def raw_limits(src: Path) -> set[str]:
    """J20: the files whose code reads a `PageRequest`'s `limit` field raw
    (`request.limit`, not `request.limit()`), outside paging.rs."""
    found: set[str] = set()
    for path in sorted(src.rglob("*.rs")):
        rel = path.relative_to(src).as_posix()
        if rel == "paging.rs" or "/tests/" in f"/{rel}" or rel.endswith("_tests.rs") or rel.endswith("tests.rs"):
            continue
        text = path.read_text(encoding="utf-8")
        for name in set(PAGE_PARAM.findall(text)):
            if re.search(r"\b" + re.escape(name) + r"\.limit\b(?!\s*\(|_or\b)", text):
                found.add(rel)
    return found


def ui_invokes(ui: Path) -> set[str]:
    names = set()
    for path in sorted(list(ui.rglob("*.ts")) + list(ui.rglob("*.tsx"))):
        rel = path.as_posix()
        if ".test." in rel or ".spec." in rel or "/types/generated/" in rel:
            continue
        names.update(INVOKE.findall(path.read_text(encoding="utf-8")))
    return names


def findings(root: Path) -> tuple[list[str], dict[str, set[str]]]:
    """Hard failures, and the per-rule sets the allowlist governs."""
    src = root / "crates" / "juggler-app" / "src"
    lib = (src / "lib.rs").read_text(encoding="utf-8") if (src / "lib.rs").exists() else ""
    defs = definitions(src)
    commands = registered(lib, {info["fn"]: name for name, info in defs.items()})
    called = ui_invokes(root / "ui" / "src")
    structs = struct_bodies(root / "crates")
    hard = [f"the UI invokes `{name}`, which isn't a registered command" for name in sorted(called - commands)]
    rules: dict[str, set[str]] = {rule: set() for rule in RULES}
    for name in sorted(commands):
        info = defs.get(name)
        if name not in called:
            rules["uncalled"].add(name)
        if info is None:
            continue
        if not info["async"] and not info["marker"]:
            rules["sync"].add(name)
        if not info["async"] and info["marker"]:
            rules["main-thread"].add(name)
            if not info["reason"]:
                hard.append(f"`{name}` is marked `// ipc: main-thread` without its reason — `// ipc: main-thread (why)`")
        if grows(info["returns"], structs):
            rules["unbounded"].add(name)
        if info["lines"] > MAX_BODY:
            rules["long"].add(name)
        feature = re.match(r"features/([a-z0-9_]+)/", info["file"])
        if "_" not in name or (feature and not name.startswith(f"{feature.group(1)}_")):
            rules["name"].add(name)
    paged = {name for name, info in defs.items() if PAGED.search(info["returns"])}
    rules["first-page"] = first_page_only(root / "ui" / "src", paged)
    rules["raw-limit"] = raw_limits(src)
    return hard, rules


def own_cursor_debt(allow: Path) -> tuple[list[str], list[str]]:
    """J20: the `unbounded` lines that page by their own cursor (debt), and
    those of them that don't name the release that pays it."""
    debt: list[str] = []
    unnamed: list[str] = []
    if allow.exists():
        for raw in allow.read_text(encoding="utf-8").splitlines():
            line, _, why = raw.partition("#")
            parts = line.split()
            if parts[:1] == ["unbounded"] and len(parts) > 1 and OWN_CURSOR.search(why):
                debt.append(parts[1])
                if not DEBT_UNTIL.search(why):
                    unnamed.append(parts[1])
    return debt, unnamed


WORDS = {
    "uncalled": "is registered but nothing in the UI calls it (I3) — call it, remove it, or list it with a date",
    "sync": "is a sync command, so Tauri runs it on the main thread — make it `async` with its work in `crate::ipc::blocking` (T1)",
    "main-thread": "runs on the main thread — make it `async`; only a command that must run there may stay, marked `// ipc: main-thread (why)` and listed with its reason",
    "unbounded": "returns a list that can grow — take a `PageRequest` and answer a `Page` (paging.rs), or list it under `unbounded` with why it stays small",
    "long": f"has a body over {MAX_BODY} lines — move the logic into the feature's service (A3)",
    "name": "isn't named <feature>_<verb> (I4)",
    "first-page": "answers a `Page`, but a UI caller reads only its first page (`page: null` or `{ cursor: null }`) — pass the cursor on (J20), or list it under `first-page` with why one page is all it shows",
    "raw-limit": "reads a `PageRequest`'s `limit` raw — use `request.limit()` or `request.limit_or(default)` (J20: one ceiling for every list)",
}


def allowed(allow: Path) -> dict[str, set[str]]:
    entries: dict[str, set[str]] = {rule: set() for rule in RULES}
    if allow.exists():
        for raw in allow.read_text(encoding="utf-8").splitlines():
            line = raw.split("#", 1)[0].strip()
            if line:
                rule, name = line.split(None, 1)
                entries.setdefault(rule, set()).add(name.split()[0])
    return entries


def check(root: Path, allow: Path) -> list[str]:
    hard, rules = findings(root)
    listed = allowed(allow)
    problems = list(hard)
    _, unnamed = own_cursor_debt(allow)
    for name in unnamed:
        problems.append(f"`{name}` pages by its own cursor (J20 debt) — its allow line names the release that moves it onto PageRequest: `until 0.5.5`")
    for rule in RULES:
        for name in sorted(rules[rule] - listed.get(rule, set())):
            problems.append(f"`{name}` {WORDS[rule]}")
        for name in sorted(listed.get(rule, set()) - rules[rule]):
            problems.append(f"`{name}` now passes `{rule}` (or is gone) — remove its line from the allowlist (it only shrinks)")
    return problems


def selftest() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        src = root / "crates" / "juggler-app" / "src"
        (src / "features" / "tools").mkdir(parents=True)
        (root / "ui" / "src").mkdir(parents=True)
        (src / "lib.rs").write_text("tauri::generate_handler![features::tools::commands::tools_catalog, commands::old_thing, commands::app_pure]")
        (src / "features" / "tools" / "commands.rs").write_text(
            "#[tauri::command]\npub async fn tools_catalog() -> u8 {\n    1\n}\n"
        )
        (src / "commands.rs").write_text(
            "#[tauri::command]\npub fn old_thing() -> u8 {\n" + "    let _x = 1;\n" * 45 + "    1\n}\n"
            "// ipc: main-thread (pure)\n#[tauri::command]\npub fn app_pure() -> u8 {\n    1\n}\n"
        )
        (root / "ui" / "src" / "a.ts").write_text('invoke("tools_catalog"); invoke<number>("old_thing"); invoke("app_pure");\n')
        allow = root / "allow"
        cases = [
            ("sync old_thing\nlong old_thing\nmain-thread app_pure\n", 0, "a thin async command, a listed marked one and a listed old one pass"),
            ("sync old_thing\nlong old_thing\n", 1, "a marked command that isn't listed fails"),
            ("long old_thing\nmain-thread app_pure\n", 1, "an unlisted sync command fails"),
            ("sync old_thing\nmain-thread app_pure\n", 1, "an unlisted long body fails"),
            ("sync old_thing\nlong old_thing\nmain-thread app_pure\nname tools_catalog\n", 1, "a listed command that passes must leave the list"),
        ]
        bad = 0
        for text, want, what in cases:
            allow.write_text(text)
            got = len(check(root, allow))
            if got != want:
                print(f"ipc-audit selftest FAILED: {what}: {got} problem(s), wanted {want}: {check(root, allow)}")
                bad += 1
        # A marker with no reason is refused, listed or not.
        (src / "quiet.rs").write_text("// ipc: main-thread\n#[tauri::command]\npub fn app_quiet() -> u8 {\n    1\n}\n")
        (src / "lib.rs").write_text("tauri::generate_handler![features::tools::commands::tools_catalog, commands::old_thing, commands::app_pure, quiet::app_quiet]")
        (root / "ui" / "src" / "c.ts").write_text('call("app_quiet");\n')
        allow.write_text("sync old_thing\nlong old_thing\nmain-thread app_pure\nmain-thread app_quiet\n")
        if not any("without its reason" in problem for problem in check(root, allow)):
            print("ipc-audit selftest FAILED: a main-thread marker needs its reason")
            bad += 1
        (src / "quiet.rs").unlink()
        (root / "ui" / "src" / "c.ts").unlink()
        (src / "lib.rs").write_text("tauri::generate_handler![features::tools::commands::tools_catalog, commands::old_thing, commands::app_pure]")
        (root / "ui" / "src" / "b.ts").write_text('invoke("tools_catalgo");\n')
        allow.write_text("sync old_thing\nlong old_thing\nmain-thread app_pure\n")
        if not any("tools_catalgo" in problem for problem in check(root, allow)):
            print("ipc-audit selftest FAILED: a typo'd invoke must fail")
            bad += 1
        # A list that can grow: a Vec, or a struct holding one, is unbounded;
        # a Page is not.
        (root / "ui" / "src" / "b.ts").unlink()
        (src / "features" / "tools" / "lists.rs").write_text(
            "pub struct ToolsReport {\n    pub rows: Vec<u8>,\n}\n"
            # A struct holding a Page of rows that hold small lists: bounded.
            "pub struct ToolsRow {\n    pub names: Vec<String>,\n}\n"
            "pub struct ToolsPaged {\n    pub rows: Page<ToolsRow>,\n}\n"
            "#[tauri::command]\npub async fn tools_paged(page: PageRequest) -> AppResult<ToolsPaged> {\n    todo!()\n}\n"
            "#[tauri::command]\npub async fn tools_rows() -> AppResult<Vec<u8>> {\n    Ok(vec![])\n}\n"
            "#[tauri::command]\npub async fn tools_report() -> AppResult<ToolsReport> {\n    todo!()\n}\n"
            "#[tauri::command]\npub async fn tools_page(page: PageRequest) -> AppResult<Page<u8>> {\n    todo!()\n}\n"
        )
        (src / "lib.rs").write_text("tauri::generate_handler![features::tools::commands::tools_catalog, commands::old_thing, commands::app_pure, features::tools::lists::tools_rows, features::tools::lists::tools_report, features::tools::lists::tools_page, features::tools::lists::tools_paged]")
        (root / "ui" / "src" / "c.ts").write_text('invoke("tools_rows"); invoke("tools_report"); invoke<Page<number>>("tools_page"); invoke("tools_paged");\n')
        allow.write_text("sync old_thing\nlong old_thing\nmain-thread app_pure\n")
        flagged = {problem.split("`")[1] for problem in check(root, allow) if "can grow" in problem}
        if flagged != {"tools_rows", "tools_report"}:
            print(f"ipc-audit selftest FAILED: unbounded lists are {flagged}, wanted tools_rows and tools_report")
            bad += 1
        allow.write_text("sync old_thing\nlong old_thing\nmain-thread app_pure\nunbounded tools_rows\nunbounded tools_report\n")
        if check(root, allow):
            print(f"ipc-audit selftest FAILED: listed lists must pass: {check(root, allow)}")
            bad += 1
        # J20: a Page command read only at its first page, a raw limit,
        # and own-cursor debt without its release.
        (src / "features" / "tools" / "lists.rs").write_text(
            "#[tauri::command]\npub async fn tools_page(request: PageRequest) -> AppResult<Page<u8>> {\n    let n = request.limit.unwrap_or(3);\n    todo!()\n}\n"
        )
        (src / "lib.rs").write_text("tauri::generate_handler![features::tools::commands::tools_catalog, commands::old_thing, commands::app_pure, features::tools::lists::tools_page]")
        (root / "ui" / "src" / "c.ts").write_text('invoke("tools_catalog"); invoke("old_thing"); invoke("app_pure"); call("tools_page", { request: null });\n')
        base = "sync old_thing\nlong old_thing\nmain-thread app_pure\n"
        allow.write_text(base)
        got = " ".join(check(root, allow))
        if "first page" not in got or "raw" not in got:
            print(f"ipc-audit selftest FAILED: a first-page-only read and a raw limit must fail: {got}")
            bad += 1
        allow.write_text(base + "first-page tools_page  # one row\nraw-limit features/tools/lists.rs  # test\n")
        if check(root, allow):
            print(f"ipc-audit selftest FAILED: listed first-page and raw-limit lines must pass: {check(root, allow)}")
            bad += 1
        allow.write_text(base + "first-page tools_page  # one row\nraw-limit features/tools/lists.rs  # test\nunbounded tools_catalog  # its own cursor\n")
        if not any("own cursor" in problem for problem in check(root, allow)):
            print("ipc-audit selftest FAILED: own-cursor debt must name its release")
            bad += 1
        # The registry form reads the same commands.
        lib = "macro_rules! app_commands {\n    Read  features::tools::commands::tools_catalog,\n    Write commands::old_thing,\n    Read  commands::app_pure,\n}"
        if registered(lib) != {"tools_catalog", "old_thing", "app_pure"}:
            print("ipc-audit selftest FAILED: the app_commands! registry must read like generate_handler!")
            bad += 1
    if bad:
        return 1
    print("ipc-audit selftest: OK")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    if "--print" in sys.argv:
        hard, rules = findings(ROOT)
        for problem in hard:
            print(f"# HARD: {problem}")
        for name in own_cursor_debt(ALLOW)[0]:
            print(f"# DEBT (own cursor): {name}")
        for rule in RULES:
            for name in sorted(rules[rule]):
                print(f"{rule} {name}")
        return 0
    problems = check(ROOT, ALLOW)
    for problem in problems:
        print(f"ipc-audit: {problem}")
    if problems:
        return 1
    _, rules = findings(ROOT)
    debt, _ = own_cursor_debt(ALLOW)
    print("ipc-audit: OK (" + ", ".join(f"{len(rules[rule])} {rule}" for rule in RULES) + f" allowlisted; {len(debt)} paged by their own cursor, each with its release)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
