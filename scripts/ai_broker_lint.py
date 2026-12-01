#!/usr/bin/env python3
"""AJ-E3835 (ADR-0041 §8, D-163): no AI engine call outside the broker.

The broker (`features/ai/broker/`) is the only caller of an engine: it
owns the queue, the lanes and the one warm instance per model. The
compiler already stops most callers (the registry's `respond`, `start` and
`release` take the broker's seal), but `AiEngine` is a public trait and an
engine can be constructed, so this lint fails, outside the engines'
modules (`features/ai/engines/`, with the trait's own seam
`features/ai/engine.rs`) and the broker:

- a call of `.respond(`, `.start(` or `.release(` on anything named as an
  engine (`engine`, `engines()`, `registry`, `apple`, `local`, `…_engine`);
- a mention of `AiEngine` or `engines::Registry`, or an engine's
  constructor (`Apple::new`, `Local::new` and their `with_*`);
- a thread or process that names a helper's program (`juggler-apple-ai`,
  `juggler-local-ai`, or an engine's `PROGRAM`) outside the engines'
  modules and the helpers' own crates.

It has no allowlist, like the engine-name rule: a hit anywhere else
fails. Exempt as `tool_literal_lint.py`: test code (`/tests/`, `*_tests.rs`,
inline `#[cfg(test)]` modules and files declared as test modules), the
harness examples (`/examples/`, dev-only), benches, generated code, and
comments.

Usage: ai_broker_lint.py [--selftest]
"""
from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(Path(__file__).resolve().parent))
import rust_tests  # noqa: E402  (one test-code finder for every lint, D-94)

HOMES = (
    "crates/juggler-app/src/features/ai/engines/",
    "crates/juggler-app/src/features/ai/broker/",
    "crates/juggler-app/src/features/ai/engine.rs",
)
HELPER_HOMES = HOMES + (
    "crates/juggler-local-ai/",
    "crates/juggler-local-ai-protocol/",
)
EXEMPT_PARTS = ("/tests/", "/fixtures/", "/examples/", "/benches/", "/generated.rs", "/target/")
EXEMPT_SUFFIXES = ("/tests.rs", "_tests.rs")

ENGINE_NAME = r"\b(?:engine|engines\(\)|engines|registry|apple|local|server|\w+_engine)"
CALL = re.compile(ENGINE_NAME + r"\s*\.\s*(respond|start|release)\s*\(")
MENTION = re.compile(
    r"\bAiEngine\b|engines::Registry\b|\b(?:Apple|Local)::(?:new|with_\w+)\b"
)
HELPER = re.compile(r"juggler-apple-ai|juggler-local-ai|\b(?:apple|local)::PROGRAM\b|juggler_local_ai_protocol::PROGRAM")
SPAWNS = re.compile(r"\bspawn\s*\(|Command::new|thread::Builder")


def code_only(text: str) -> str:
    """`text` without its comment lines (`//`, `///`, `//!`, `*`, `/*`)."""
    return "\n".join(
        "" if line.lstrip().startswith(("//", "*", "/*")) else line for line in text.splitlines()
    )


def exempt(rel: str) -> bool:
    return any(part in f"/{rel}" for part in EXEMPT_PARTS) or f"/{rel}".endswith(EXEMPT_SUFFIXES)


def check(root: Path) -> list[str]:
    problems: list[str] = []
    base = root / "crates"
    if not base.exists():
        return problems
    tests = rust_tests.test_files(root)
    for path in sorted(base.rglob("*.rs")):
        rel = path.relative_to(root).as_posix()
        if exempt(rel) or rel in tests:
            continue
        text = code_only(rust_tests.blank_tests(path.read_text(encoding="utf-8", errors="replace")))
        home = rel.startswith(HOMES)
        helper_home = rel.startswith(HELPER_HOMES)
        spawns = bool(SPAWNS.search(text))
        for number, line in enumerate(text.splitlines(), 1):
            if not home:
                for match in CALL.finditer(line):
                    problems.append(
                        f"{rel}:{number}: {match.group(0)!r}: an engine called outside the broker — submit through the broker (ADR-0041 §8)"
                    )
                for match in MENTION.finditer(line):
                    problems.append(
                        f"{rel}:{number}: {match.group(0)!r}: an engine named outside the engines and the broker (ADR-0041 §8)"
                    )
            if not helper_home and spawns:
                for match in HELPER.finditer(line):
                    problems.append(
                        f"{rel}:{number}: {match.group(0)!r}: a helper's program started outside the engines (ADR-0041 §8)"
                    )
    return problems


def selftest() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        app = root / "crates/juggler-app/src"
        (app / "features/ai/engines").mkdir(parents=True)
        (app / "features/ai/broker").mkdir(parents=True)
        (app / "features/feed").mkdir(parents=True)
        (root / "crates/juggler-app/examples").mkdir(parents=True)
        # Homes: every pattern allowed.
        (app / "features/ai/engines/apple.rs").write_text(
            'pub const PROGRAM: &str = "juggler-apple-ai";\n'
            'fn s() { std::process::Command::new(PROGRAM); }\n'
            'impl AiEngine for Apple { fn f(&self) { self.release(); } }\n'
        )
        (app / "features/ai/broker/worker.rs").write_text(
            "fn w(engines: &dyn Engines) { engines.respond(&c, &r, &s, &SEAL); engines.start(&c, &s, &SEAL); }\n"
        )
        (app / "features/ai/engine.rs").write_text("pub trait AiEngine: Send + Sync {}\n")
        # Each pattern outside: one hit each.
        (app / "features/feed/a.rs").write_text(
            "fn a(engine: &dyn X) { engine.respond(\"m\", &r, &s); }\n"
        )
        (app / "features/feed/b.rs").write_text("fn b(s: &Service) { s.engines().release(); }\n")
        (app / "features/feed/c.rs").write_text("fn c(e: &dyn AiEngine) {}\n")
        (app / "features/feed/d.rs").write_text("use crate::features::ai::engines::Registry;\n")
        (app / "features/feed/e.rs").write_text("fn e() { let _ = Apple::with_program(None); }\n")
        (app / "features/feed/f.rs").write_text(
            'fn f() { std::thread::spawn(|| std::process::Command::new("juggler-local-ai")); }\n'
        )
        (app / "features/feed/g.rs").write_text("fn g(local_engine: &L) { local_engine.start(\"m\", &s); }\n")
        # Exempt: comments, test modules, test files, examples, and a
        # name that isn't an engine.
        (app / "features/feed/h.rs").write_text(
            "/// engine.respond( in prose; AiEngine too.\n"
            "fn h(watch: &W) { watch.start(); timer.release(); }\n"
            "#[cfg(test)]\nmod tests { fn t(engine: &E) { engine.respond(); let _ = Apple::new(); } }\n"
        )
        (app / "features/feed/h_tests.rs").write_text("fn t(e: &dyn AiEngine) { e.release(); }\n")
        (root / "crates/juggler-app/examples/round.rs").write_text("fn r() { let _ = Apple::with_program(None); }\n")
        got = check(root)
        want = 7
        if len(got) != want:
            print(f"ai-broker-lint selftest FAILED: {len(got)} problem(s), wanted {want}")
            for problem in got:
                print(f"  {problem}")
            return 1
    print("ai-broker-lint selftest: OK")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    problems = check(ROOT)
    for problem in problems:
        print(f"ai-broker-lint: {problem}")
    if problems:
        return 1
    print("ai-broker-lint: OK (no engine call, name or helper start outside the broker and the engines)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
