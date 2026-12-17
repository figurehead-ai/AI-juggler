#!/usr/bin/env python3
"""Bot memory v2 (docs/design/bot-memory-v2.md §4, §13.1): kinds are data.

Every kind Bot's memory knows (node kinds, event kinds, predicates,
quality dimensions, Note/Commitment/Procedure kinds) is a row of the
registry in `crates/juggler-app/src/features/ai/world/pack/`. Code reads a
kind's rules there; it never keeps a list or a `match` of kind names of
its own, or a new kind would need Rust in ten files (the 0.5.9 audit
found about twenty such tables).

The registered kind names (node kinds, event kinds, predicates, and
Note/Commitment/Procedure kinds; a quality dimension's name is a scale,
not a kind) are read from the registry's own export,
`ui/src/types/generated/memoryRegistry.ts` (written by the registry's
test; `scripts/ts_types_fresh.sh` keeps it fresh).

Scanned: where Bot's memory and world model are read and written
(SCOPES: `features/{ai,bot,reports,learning,watches}`, core's
`storage/memory`, the memory screen's UI). The same words elsewhere (a
pool member's kind, a rail page, a notice kind) are those modules' own
types, not the registry's kinds; a new memory consumer joins SCOPES.
Never scanned: the registry itself, the adapters, generated files and
test code.

Fails, in scope, on a string match over registered names:

  arm      a Rust `match` arm whose pattern holds a registered name
           (`"session" =>`, `"fact" | "question" =>`, `("turn_summary", _) =>`),
           or a TS `case "session":`.
  matches  a Rust `matches!(…, "session" | "pool")`.
  compare  `== "account"`, `!= "account"` (TS `===`, `!==` too), either side.
  table    a list of two or more registered names: a Rust or TS array of
           string literals (`["session", "task", …]`), an SQL `IN ('memory',
           'fact', …)`, or a TS object keyed by them (`{ session: …,
           project: … }`).

Today's leftovers are in `scripts/check_kinds_as_data.baseline`, one line
per file and rule with its count and the workstream that removes it. A
file may not pass its count; the list only shrinks (a count higher than
the file's sites fails too, so it leaves with its fix).

Usage: scripts/check_kinds_as_data.py [--selftest] [--print]
  --print   the baseline the tree has now (to replace the file after a fix)
"""
from __future__ import annotations

import json
import re
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
import rust_tests  # noqa: E402  (one test-code finder for every lint, D-94)

REGISTRY_TS = Path("ui/src/types/generated/memoryRegistry.ts")
BASELINE = ROOT / "scripts" / "check_kinds_as_data.baseline"
SCOPES = (
    "crates/juggler-app/src/features/ai/",
    "crates/juggler-app/src/features/bot/",
    "crates/juggler-app/src/features/reports/",
    "crates/juggler-app/src/features/learning/",
    "crates/juggler-app/src/features/watches/",
    "crates/juggler-core/src/storage/memory/",
    "ui/src/components/bot/memory/",
    "ui/src/lib/bot-memory.ts",
)
EXEMPT_PARTS = (
    "crates/juggler-app/src/features/ai/world/pack/",
    "crates/juggler-app/src/features/ai/world/pack.rs",
    "crates/juggler-adapter/",
    "crates/juggler-adapters/",
    "/types/generated/",
    "/target/",
    "/node_modules/",
    "/tests/",
    "/fixtures/",
)
KIND_TABLES = ("kinds", "events", "predicates", "forms")
LIT = re.compile(r'"([a-z_]+)"')
SQL_IN = re.compile(r"\bIN\s*\(\s*('[a-z_]+'(?:\s*,\s*'[a-z_]+')+)\s*\)", re.I)
COMPARE = re.compile(r'(?:[!=]==?\s*"([a-z_]+)")|(?:"([a-z_]+)"\s*[!=]==?)')
MATCHES = re.compile(r"\bmatches!\s*\(")
ARM = re.compile(r'^\s*(?P<pat>[^=;{}]*?"[a-z_]+"[^=;{}]*?)(?:\s+if\s[^;]*)?=>')
ARM_PAT = re.compile(r'^[\s()|,_&A-Za-z0-9"]*$')
CASE = re.compile(r'\bcase\s+"([a-z_]+)"\s*:')
OBJ_KEY = re.compile(r"^\s*([a-z_]+)\s*:\s*\S")


def registered(root: Path) -> set[str]:
    """The registry's kind names, from its generated export (the JSON
    after `MEMORY_REGISTRY … =`)."""
    path = root / REGISTRY_TS
    if not path.exists():
        return set()
    text = path.read_text(encoding="utf-8")
    start = text.find("{", text.find("MEMORY_REGISTRY"))
    end = text.rfind("}")
    if start < 0 or end < start:
        return set()
    data = json.loads(text[start:end + 1])
    return {row["name"] for table in KIND_TABLES for row in data.get(table, [])}


def strip_comments(text: str, rust: bool) -> str:
    """`text` without `//` and `/* */` comments (strings and line breaks
    kept, so line numbers stay right)."""
    out: list[str] = []
    i = 0
    quote = None
    n = len(text)
    while i < n:
        c = text[i]
        if quote:
            out.append(c)
            if c == "\\" and i + 1 < n:
                out.append(text[i + 1])
                i += 2
                continue
            if c == quote:
                quote = None
            i += 1
            continue
        if c == '"' or (not rust and c in "'`"):
            quote = c
            out.append(c)
            i += 1
            continue
        if text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if text.startswith("/*", i):
            j = text.find("*/", i + 2)
            out.append("\n" * text.count("\n", i, j if j >= 0 else n))
            i = n if j < 0 else j + 2
            continue
        out.append(c)
        i += 1
    return "".join(out)


def balanced(text: str, start: int, open_c: str, close_c: str) -> str:
    """From `text[start]` (an opener) to its closer, strings skipped."""
    depth = 0
    quote = None
    for k in range(start, min(len(text), start + 4000)):
        c = text[k]
        if quote:
            if c == "\\":
                continue
            if c == quote:
                quote = None
            continue
        if c == '"':
            quote = c
        elif c == open_c:
            depth += 1
        elif c == close_c:
            depth -= 1
            if depth == 0:
                return text[start:k + 1]
    return text[start:start + 200]


def array_tables(code: str, names: set[str]) -> list[int]:
    """Lines where an array of only string literals holds 2+ names."""
    found = []
    for m in re.finditer(r"\[", code):
        body = balanced(code, m.start(), "[", "]")
        inner = body[1:-1]
        if '"' not in inner:
            continue
        rest = LIT.sub("", inner)
        if re.fullmatch(r"[\s,]*", rest) is None:
            continue
        hits = {x for x in LIT.findall(inner) if x in names}
        if len(hits) >= 2:
            found.append(code.count("\n", 0, m.start()) + 1)
    return found


def object_tables(code: str, names: set[str]) -> list[int]:
    """TS: lines opening an object literal keyed by 2+ names."""
    found = []
    for m in re.finditer(r"\{", code):
        body = balanced(code, m.start(), "{", "}")
        keys = [k for line in body[1:-1].splitlines() for k in OBJ_KEY.findall(line)]
        keys += re.findall(r"[{,]\s*([a-z_]+)\s*:", body)
        hits = {k for k in keys if k in names}
        if len(hits) >= 2:
            found.append(code.count("\n", 0, m.start()) + 1)
    return found


def sites(code: str, names: set[str], rust: bool) -> list[tuple[int, str]]:
    """(line, rule) for every string match over `names` in `code`."""
    out: set[tuple[int, str]] = set()
    lines = code.splitlines()
    for no, line in enumerate(lines, 1):
        for m in COMPARE.finditer(line):
            if (m.group(1) or m.group(2)) in names:
                out.add((no, "compare"))
        if rust:
            arm = ARM.match(line)
            if arm and ARM_PAT.match(arm.group("pat")) and any(x in names for x in LIT.findall(arm.group("pat"))):
                out.add((no, "arm"))
        else:
            if any(x in names for x in CASE.findall(line)):
                out.add((no, "arm"))
        for m in SQL_IN.finditer(line):
            if len({x.strip("' ") for x in m.group(1).split(",")} & names) >= 2:
                out.add((no, "table"))
    if rust:
        for m in MATCHES.finditer(code):
            body = balanced(code, m.end() - 1, "(", ")")
            if any(x in names for x in LIT.findall(body)):
                out.add((code.count("\n", 0, m.start()) + 1, "matches"))
    for no in array_tables(code, names):
        out.add((no, "table"))
    if not rust:
        for no in object_tables(code, names):
            out.add((no, "table"))
    return sorted(out)


def scanned(root: Path) -> list[Path]:
    tests = rust_tests.test_files(root)
    files = []
    for base, pattern in ((root / "crates", "*.rs"), (root / "ui" / "src", "*.ts"), (root / "ui" / "src", "*.tsx")):
        if not base.exists():
            continue
        for path in sorted(base.rglob(pattern)):
            rel = path.relative_to(root).as_posix()
            if not rel.startswith(SCOPES):
                continue
            if any(part in f"/{rel}" for part in EXEMPT_PARTS) or rel in tests:
                continue
            if ".test." in rel or ".spec." in rel or path.name in ("tests.rs",) or path.stem.endswith("_tests"):
                continue
            files.append(path)
    return files


def find(root: Path) -> Counter:
    names = registered(root)
    counts: Counter = Counter()
    if not names:
        return counts
    for path in scanned(root):
        rel = path.relative_to(root).as_posix()
        rust = path.suffix == ".rs"
        text = path.read_text(encoding="utf-8", errors="replace")
        if rust:
            text = rust_tests.blank_tests(text)
        code = strip_comments(text, rust)
        for _, rule in sites(code, names, rust):
            counts[(rel, rule)] += 1
    return counts


def read_baseline(path: Path) -> dict[tuple[str, str], int]:
    out: dict[tuple[str, str], int] = {}
    if path.exists():
        for raw in path.read_text(encoding="utf-8").splitlines():
            line = raw.split("#", 1)[0].strip()
            if line:
                rel, rule, n = line.split()
                out[(rel, rule)] = int(n)
    return out


def check(root: Path, baseline: Path) -> list[str]:
    if not registered(root):
        return [f"{REGISTRY_TS}: missing (run `cargo test -p juggler-app --lib memory_registry_ts`)"]
    found = find(root)
    allowed = read_baseline(baseline)
    problems = []
    for key, n in sorted(found.items()):
        cap = allowed.get(key, 0)
        if n > cap:
            rel, rule = key
            problems.append(
                f"{rel}: {n} {rule} site(s) over registered kind names (baseline {cap}) — "
                "read the kind's rules from the registry (world::pack), never a match of names"
            )
    for key, cap in sorted(allowed.items()):
        n = found.get(key, 0)
        if n < cap:
            rel, rule = key
            problems.append(f"{rel} {rule}: baseline says {cap}, the file has {n} — lower its line in {baseline.name}")
    return problems


def selftest() -> int:
    failures = 0

    def expect(label: str, got, want) -> None:
        nonlocal failures
        if got != want:
            failures += 1
            print(f"selftest FAIL {label}: got {got!r}, want {want!r}")

    names = {"session", "task", "account", "pool", "memory", "fact", "question", "turn_summary", "limit_hit"}
    rule = lambda code, rust=True: [r for _, r in sites(strip_comments(code, rust), names, rust)]  # noqa: E731
    expect("arm", rule('match kind {\n    "session" => 1,\n    _ => 0,\n}'), ["arm"])
    expect("or-arm", rule('    "fact" | "question" => note(label),'), ["arm"])
    expect("tuple-arm", rule('        ("turn_summary", "turn") => {'), ["arm"])
    expect("guard-arm", rule('        (kind, _) if kind == "pool" => x,'), ["compare"])
    expect("other-arm", rule('    "limit" | "cap" => (0.6, -1),'), [])
    expect("call-not-arm", rule('    let x = f("session") => y;'), [])
    expect("matches", rule('if matches!(kind, "session" | "pool") {}'), ["matches"])
    expect("compare", rule('if kind == "account" {}'), ["compare"])
    expect("compare-left", rule('if "account" != kind {}'), ["compare"])
    expect("compare-other", rule('if kind == "question_mark" {}'), [])
    expect("table", rule('const K: &[&str] = &[\n    "session",\n    "task",\n];'), ["table"])
    expect("one-name", rule('const K: &[&str] = &["session", "chat"];'), [])
    expect("mixed-array", rule('let a = [f("session"), g("task")];'), [])
    expect("sql", rule('const S: &str = "kind IN (\'memory\', \'fact\')";'), ["table"])
    expect("comment", rule('// if kind == "session" {}\nlet x = 1;'), [])
    expect("string-url", rule('let u = "https://x"; if k == "task" {}'), ["compare"])
    expect("ts-case", rule('switch (k) { case "session": return 1; }', False), ["arm"])
    expect("ts-compare", rule('if (kind === "memory") x();', False), ["compare"])
    expect("ts-object", rule('const W = {\n  session: "Session",\n  task: "Task",\n};', False), ["table"])
    expect("ts-object-one", rule('const W = { session: "Session", other: "x" };', False), [])

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        gen = root / REGISTRY_TS
        gen.parent.mkdir(parents=True)
        gen.write_text('export const MEMORY_REGISTRY: X = ' + json.dumps({"kinds": [{"name": "session"}, {"name": "task"}], "qualities": [{"name": "level"}]}) + ";\n")
        expect("kinds, not scales", registered(root), {"session", "task"})
        src = root / "crates" / "juggler-app" / "src" / "features" / "bot"
        src.mkdir(parents=True)
        (src / "a.rs").write_text('fn f(k: &str) -> u8 {\n    match k {\n        "session" => 1,\n        _ => 0,\n    }\n}\n')
        (root / "crates" / "juggler-app" / "src" / "features" / "pools").mkdir(parents=True)
        (root / "crates" / "juggler-app" / "src" / "features" / "pools" / "c.rs").write_text('fn p(k: &str) -> bool { k == "session" }\n')
        (src / "b.rs").write_text('fn g(k: &str) -> bool { k == "task" }\n#[cfg(test)]\nmod tests { fn h(k: &str) -> bool { k == "session" } }\n')
        reg = root / "crates" / "juggler-app" / "src" / "features" / "ai" / "world" / "pack"
        reg.mkdir(parents=True)
        (reg / "kinds.rs").write_text('const K: &[&str] = &["session", "task"];\n')
        base = root / "baseline"
        base.write_text("crates/juggler-app/src/features/bot/a.rs arm 1  # W9\n")
        expect("new site fails", check(root, base), [
            "crates/juggler-app/src/features/bot/b.rs: 1 compare site(s) over registered kind names (baseline 0) — read the kind's rules from the registry (world::pack), never a match of names"
        ])
        base.write_text("crates/juggler-app/src/features/bot/a.rs arm 1\ncrates/juggler-app/src/features/bot/b.rs compare 1\n")
        expect("baselined passes", check(root, base), [])
        base.write_text("crates/juggler-app/src/features/bot/a.rs arm 2\ncrates/juggler-app/src/features/bot/b.rs compare 1\n")
        expect("stale baseline fails", len(check(root, base)), 1)
        gen.unlink()
        expect("no registry fails", len(check(root, base)), 1)

    print("selftest:", "FAIL" if failures else "OK")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return selftest()
    if "--print" in argv:
        for (rel, rule), n in sorted(find(ROOT).items()):
            print(f"{rel} {rule} {n}")
        return 0
    problems = check(ROOT, BASELINE)
    for p in problems:
        print(p)
    if problems:
        print(f"kinds-as-data: {len(problems)} problem(s) (docs/design/bot-memory-v2.md §4)")
        return 1
    print("kinds-as-data: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
