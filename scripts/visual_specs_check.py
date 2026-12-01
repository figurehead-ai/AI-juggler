#!/usr/bin/env python3
"""Every visual spec is run by a CI job, or says why not (D-117, D-118).

Two specs went unchecked unnoticed: eleven gallery families tagged a gate
state (`gate(...)`, the `@gate` tag) that ui/playwright.regression.config.ts
never listed in GALLERY_SPECS, so CI never compared them (cb445514a); and
attention-budget.spec.ts, an assertion spec, ran in no job at all until
scripts/a11y_gate.sh named it (9814a659f). For each
ui/tests/visual/**/*.spec.ts this fails when:

1. it tags a gate state but isn't in GALLERY_SPECS, unless
   scripts/visual_specs.allow lists it as `elsewhere`, naming the job that
   runs it instead (and a CI step really names it);
2. no CI job runs it: not compared by the gallery gate (in GALLERY_SPECS
   with a gate state), not matched by the regression config's own
   `testMatch`, and not named by any step CI runs (a `tests/visual/<x>.spec.ts`
   path, or a `playwright test <filter>` argument, in .github/workflows/*.yml
   or a script they call, followed script to script), unless the allowlist
   says why: `local` (by design never in CI: a wall-clock budget, a run
   behind its own switch) or `gap` (could run in CI, no job does yet; the
   list only shrinks).

And, so the lists can't rot: a GALLERY_SPECS name with no spec, or with no
gate state (the gallery project's `grep: /@gate/` then runs nothing from
it), fails; so does an allowlist line for a spec that's gone, one CI now
runs, or one with no reason. A whole-folder run (the on-demand sweep, which
reports and gates nothing) names no spec, so it doesn't count.

Baselines too (0.5.3 H28: gallery and regression baselines drifted unseen,
and a baseline no test compares can't fail): every file under
ui/tests/visual/__baselines__/ must be in the gate's record of what it
compares, `__baselines__/compared.txt`, and every line there must be a
file. The record is the gate's own: each comparison notes its baseline as
a test annotation (axe-gallery.ts), `scripts/visual_gate.sh --update`
writes the record from a whole run's report, and CI's `visual` job checks
a whole run against it (`--report`), so neither the record nor a baseline
can go stale unseen.

Usage: scripts/visual_specs_check.py [--selftest]
       scripts/visual_specs_check.py --report <visual-gate.json> [--write]
"""
from __future__ import annotations

import json
import re
import shlex
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VISUAL = "ui/tests/visual"
REGRESSION_CONFIG = "ui/playwright.regression.config.ts"
ALLOW = "scripts/visual_specs.allow"
BASELINES = "ui/tests/visual/__baselines__"
RECORD = f"{BASELINES}/compared.txt"
RECORD_HEAD = """# The visual gate's record (0.5.4 H28): every baseline a whole gate run
# compares, one per line, relative to this folder. Written by
# `scripts/visual_gate.sh --update` from the run's report; CI's `visual` job
# checks each whole run against it and scripts/visual_specs_check.py fails
# on a baseline not listed here (compared by nothing) or a line with no file.
"""
WORKFLOWS = ".github/workflows"
SELF = "scripts/visual_specs_check.py"
KINDS = ("elsewhere", "local", "gap")

GATE = re.compile(r"\bgate\(|@gate\b")
SPEC_PATH = re.compile(r"tests/visual/([\w./-]+?)\.spec\.ts")
SCRIPT_REF = re.compile(r"scripts/[\w./-]+\.(?:sh|py|mjs|js)\b")
# Playwright options that take their value as the next word.
VALUE_OPTS = {
    "-c", "--config", "-g", "--grep", "--grep-invert", "--shard", "--reporter",
    "--project", "-j", "--workers", "--retries", "--timeout", "--output",
    "--max-failures", "--repeat-each", "--global-timeout", "--trace", "--tsconfig",
}


@dataclass
class Coverage:
    gallery: set[str] = field(default_factory=set)      # GALLERY_SPECS
    config_runs: bool = False                            # a CI step runs the config
    regression: list[re.Pattern] = field(default_factory=list)
    named: dict[str, set[str]] = field(default_factory=dict)  # spec -> CI files


def strip_comments(text: str, suffix: str) -> str:
    """Whole-line comments out, so prose naming a spec isn't a run of it."""
    mark = "//" if suffix in (".mjs", ".js", ".ts") else "#"
    return "\n".join("" if line.lstrip().startswith(mark) else line for line in text.splitlines())


def gallery_specs(config: str) -> set[str]:
    match = re.search(r"const GALLERY_SPECS\s*=\s*\[(.*?)\];", config, re.S)
    if not match:
        return set()
    body = re.sub(r"//[^\n]*", "", match.group(1))
    return {a or b for a, b in re.findall(r"\"([^\"]+)\"|'([^']+)'", body)}


def literal_test_matches(config: str) -> list[re.Pattern]:
    """The config's `testMatch: /regex/` literals (GALLERY_SPECS' is built)."""
    return [re.compile(m) for m in re.findall(r"testMatch:\s*/((?:\\/|[^/\n])+)/[a-z]*", config)]


def playwright_filters(text: str) -> list[str]:
    """The file filters of each `playwright test` command in `text`."""
    text = text.replace("\\\n", " ")
    filters = []
    for line in text.splitlines():
        at = line.find("playwright test")
        if at < 0:
            continue
        rest = re.split(r"\s(?:\|\|?|&&|;|>|2>)\s", line[at + len("playwright test"):])[0]
        try:
            words = shlex.split(rest)
        except ValueError:
            words = rest.split()
        skip = False
        for word in words:
            if skip:
                skip = False
            elif word.startswith("-"):
                skip = "=" not in word and word in VALUE_OPTS
            elif "$" not in word:
                filters.append(word)
    return filters


def ci_files(root: Path) -> dict[str, str]:
    """Every workflow, and every script one runs (followed script to
    script), relative path -> text without whole-line comments."""
    seen: dict[str, str] = {}
    queue = sorted(p.relative_to(root).as_posix() for p in (root / WORKFLOWS).glob("*.y*ml"))
    while queue:
        rel = queue.pop(0)
        if rel in seen or rel == SELF:  # the check names specs; it runs none
            continue
        path = root / rel
        if not path.is_file():
            continue
        text = strip_comments(path.read_text(encoding="utf-8", errors="replace"), path.suffix)
        seen[rel] = text
        queue.extend(ref for ref in SCRIPT_REF.findall(text) if ref not in seen)
    return seen


def specs(root: Path) -> dict[str, str]:
    base = root / VISUAL
    return {
        p.relative_to(base).as_posix()[: -len(".spec.ts")]: p.read_text(encoding="utf-8", errors="replace")
        for p in sorted(base.rglob("*.spec.ts"))
        if "node_modules" not in p.parts and "__baselines__" not in p.parts
    }


def coverage(root: Path, names: list[str]) -> Coverage:
    cov = Coverage()
    config_path = root / REGRESSION_CONFIG
    config = config_path.read_text(encoding="utf-8") if config_path.is_file() else ""
    cov.gallery = gallery_specs(config)
    files = ci_files(root)
    cov.config_runs = any(Path(REGRESSION_CONFIG).name in text for text in files.values())
    if cov.config_runs:
        cov.regression = literal_test_matches(config)
    for rel, text in files.items():
        hits = set(SPEC_PATH.findall(text))
        for flt in playwright_filters(text):
            try:
                pattern = re.compile(flt)
            except re.error:
                pattern = re.compile(re.escape(flt))
            hits |= {n for n in names if pattern.search(f"tests/visual/{n}.spec.ts")}
        for name in hits:
            cov.named.setdefault(name, set()).add(rel)
    return cov


def load_allow(root: Path) -> tuple[dict[str, tuple[str, str]], list[str]]:
    allow, problems = {}, []
    path = root / ALLOW
    if not path.is_file():
        return allow, problems
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(None, 2)
        if len(parts) < 3 or parts[0] not in KINDS:
            problems.append(f"{ALLOW}:{n}: want `<{'|'.join(KINDS)}> <spec> <reason>`, got: {line}")
            continue
        allow[parts[1]] = (parts[0], parts[2])
    return allow, problems


def read_record(root: Path) -> set[str] | None:
    path = root / RECORD
    if not path.is_file():
        return None
    return {
        line.strip()
        for line in path.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }


def baseline_files(root: Path) -> set[str]:
    base = root / BASELINES
    return {p.relative_to(base).as_posix() for p in base.rglob("*.png")} if base.is_dir() else set()


def baseline_problems(root: Path) -> list[str]:
    """Every baseline is one the gate compares, and the record names only files."""
    files = baseline_files(root)
    record = read_record(root)
    if record is None:
        return [f"{RECORD} is missing, so nothing says which of the {len(files)} baselines the gate compares; write it with scripts/visual_gate.sh --update"] if files else []
    problems = [
        f"{BASELINES}/{name}: no gate test compares this baseline (it isn't in {RECORD}), so it can drift unseen; delete it, or bring its screen into a gate test and retake the record (scripts/visual_gate.sh --update)"
        for name in sorted(files - record)
    ]
    problems += [
        f"{RECORD}: lists {name}, but there is no such baseline; retake the record (scripts/visual_gate.sh --update)"
        for name in sorted(record - files)
    ]
    return problems


def report_baselines(report: dict) -> set[str]:
    """The baselines a gate run compared: its tests' `baseline` annotations."""
    found: set[str] = set()

    def note(annotations: list | None) -> None:
        for a in annotations or ():
            if a.get("type") == "baseline" and a.get("description"):
                found.add(a["description"])

    def walk(suite: dict) -> None:
        for spec in suite.get("specs", []):
            for test in spec.get("tests", []):
                note(test.get("annotations"))
                for result in test.get("results", []):
                    note(result.get("annotations"))
        for child in suite.get("suites", []):
            walk(child)

    for suite in report.get("suites", []):
        walk(suite)
    return found


def check_report(root: Path, report_path: Path, write: bool) -> list[str]:
    """A whole gate run against the record: `write` retakes it instead."""
    try:
        report = json.loads(report_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as err:
        return [f"{report_path}: no gate report to read ({err})"]
    compared = report_baselines(report)
    if not compared:
        return [f"{report_path}: the run noted no baseline it compared (axe-gallery.ts' record is off, or this isn't a gate run)"]
    if write:
        (root / RECORD).write_text(RECORD_HEAD + "".join(f"{name}\n" for name in sorted(compared)), encoding="utf-8")
        return []
    record = read_record(root) or set()
    problems = [
        f"{name}: the run compared it, but {RECORD} doesn't list it; retake the record (scripts/visual_gate.sh --update)"
        for name in sorted(compared - record)
    ]
    problems += [
        f"{name}: listed in {RECORD}, but the whole run compared nothing there: the test that took it no longer does; delete the baseline and its line"
        for name in sorted(record - compared)
    ]
    return problems


def check(root: Path) -> tuple[list[str], dict[str, int]]:
    found = specs(root)
    names = sorted(found)
    cov = coverage(root, names)
    allow, problems = load_allow(root)
    tally = {"gallery": 0, "regression": 0, "named": 0, "local": 0, "gap": 0}

    for name in sorted(cov.gallery - set(found)):
        problems.append(f"{name}: in GALLERY_SPECS but there is no {VISUAL}/{name}.spec.ts")

    for name in names:
        gate = bool(GATE.search(found[name]))
        listed = name in cov.gallery
        regression = any(p.search(f"{name}.spec.ts") for p in cov.regression)
        named = sorted(cov.named.get(name, ()))
        kind, _reason = allow.get(name, (None, ""))
        if listed and not gate:
            problems.append(f"{name}: in GALLERY_SPECS but tags no gate() state, so the gallery gate runs nothing from it")
        if gate and not listed:
            if kind != "elsewhere":
                problems.append(f"{name}: tags a gate() state but isn't in GALLERY_SPECS ({REGRESSION_CONFIG}), so CI never compares it; list it there, or allowlist it as `elsewhere` naming the job that runs it")
            elif not (named or regression):
                problems.append(f"{name}: allowlisted as run elsewhere, but no CI step names it")
        elif kind == "elsewhere":
            problems.append(f"{name}: allowlisted as `elsewhere` but {'is in GALLERY_SPECS' if listed else 'tags no gate state'}; drop its line from {ALLOW}")
        compared = listed and gate and cov.config_runs
        if compared or regression or named:
            tally["gallery" if compared else "regression" if regression else "named"] += 1
            if kind in ("local", "gap"):
                problems.append(f"{name}: allowlisted as `{kind}` but CI runs it now ({', '.join(named) or 'the visual gate'}); drop its line from {ALLOW}")
        elif kind in ("local", "gap"):
            tally[kind] += 1
        elif not (gate and not listed):  # rule 1 already said it
            problems.append(f"{name}: run by no CI job (no gallery-gate compare, no regression testMatch, named by no workflow or script CI runs); add it to its job, or allowlist it in {ALLOW} with why")

    for name, (kind, reason) in sorted(allow.items()):
        if name not in found:
            problems.append(f"{name}: allowlisted ({kind}) but there is no {VISUAL}/{name}.spec.ts; drop its line")
        elif len(reason.strip()) < 12:
            problems.append(f"{name}: its allowlist line gives no real reason")
    problems += baseline_problems(root)
    return problems, tally


def selftest() -> int:
    failures = 0

    def expect(label: str, cond: bool, got: object = "") -> None:
        nonlocal failures
        if not cond:
            failures += 1
            print(f"selftest FAIL: {label} {got}")

    config = """
const GALLERY_SPECS = [
  "listed-gallery",
  // "commented-out",
];
export default defineConfig({ projects: [
  { name: "regression", testMatch: /regression\\.spec\\.ts/ },
  { name: "gallery", testMatch: new RegExp(`(${GALLERY_SPECS.join("|")})`), grep: /@gate/ },
]});
"""
    workflow = """
jobs:
  visual:
    steps:
      # tests/visual/commented.spec.ts is named only in prose here
      - run: pnpm exec playwright test -c playwright.regression.config.ts --shard="$SHARD/4"
  a11y:
    steps:
      - run: ./scripts/a11y_gate.sh --shard="$SHARD/6"
  happo:
    steps:
      - run: pnpm exec happo -- pnpm exec playwright test filtered --grep "x — 1280x800"
  static:
    steps:
      - run: python3 scripts/visual_specs_check.py
"""
    a11y = 'pnpm exec playwright test \\\n  tests/visual/assertion.spec.ts \\\n  "$@"\n'

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / VISUAL).mkdir(parents=True)
        (root / WORKFLOWS).mkdir(parents=True)
        (root / "scripts").mkdir()
        (root / REGRESSION_CONFIG).write_text(config, encoding="utf-8")
        (root / WORKFLOWS / "ci.yml").write_text(workflow, encoding="utf-8")
        (root / "scripts/a11y_gate.sh").write_text(a11y, encoding="utf-8")
        # The check itself, called by CI, names specs but runs none.
        (root / SELF).write_text('playwright test orphan\n"tests/visual/commented.spec.ts"\n', encoding="utf-8")

        def spec(name: str, body: str) -> None:
            (root / VISUAL / f"{name}.spec.ts").write_text(body, encoding="utf-8")

        def run() -> list[str]:
            return check(root)[0]

        spec("listed-gallery", 'test("a", gate("01-a"), async () => {});')
        spec("regression", 'test("rail", async () => {});')
        spec("assertion", 'test("budget", async () => { await page.goto("/"); navigate(); });')
        spec("filtered", 'test("x", async () => {});')
        expect("a listed gate spec, the regression spec, an a11y-gate spec and a filtered one pass", run() == [], run())

        spec("unlisted-gallery", 'test("b", { tag: "@gate" }, async () => {});')
        got = run()
        expect("an unlisted gate spec fails", any(p.startswith("unlisted-gallery: tags a gate() state") for p in got), got)
        expect("…once, not also as an orphan", len([p for p in got if p.startswith("unlisted-gallery")]) == 1, got)
        (root / ALLOW).write_text("elsewhere unlisted-gallery the a11y job (scripts/a11y_gate.sh) runs it\n", encoding="utf-8")
        got = run()
        expect("an `elsewhere` gate spec no CI step names fails", any("no CI step names it" in p for p in got), got)
        (root / "scripts/a11y_gate.sh").write_text(a11y + "tests/visual/unlisted-gallery.spec.ts\n", encoding="utf-8")
        expect("an `elsewhere` gate spec a CI script names passes", run() == [], run())

        spec("orphan", 'test("lonely", async () => {});')
        spec("commented", 'test("prose only", async () => {});')
        got = run()
        expect("an orphan spec fails", any(p.startswith("orphan: run by no CI job") for p in got), got)
        expect("a spec named only in a comment is an orphan", any(p.startswith("commented: run by no CI job") for p in got), got)

        allow = (root / ALLOW).read_text(encoding="utf-8")
        (root / ALLOW).write_text(allow + "local orphan a wall-clock budget, run by `just load-gate` only\ngap commented could run in CI; no job does yet\n", encoding="utf-8")
        expect("allowlisted specs pass", run() == [], run())
        expect("…and are tallied", check(root)[1]["local"] == 1 and check(root)[1]["gap"] == 1, check(root)[1])

        (root / ALLOW).write_text(allow + "local orphan a wall-clock budget, run by `just load-gate` only\ngap commented could run in CI; no job does yet\ngap assertion could run in CI\ngap gone-spec this spec was deleted long ago\nlocal filtered ok\n", encoding="utf-8")
        got = run()
        expect("an allowlisted spec CI now runs fails", any(p.startswith("assertion: allowlisted as `gap` but CI runs it now") for p in got), got)
        expect("an allowlisted spec that's gone fails", any(p.startswith("gone-spec: allowlisted") for p in got), got)
        expect("an allowlist line with no real reason fails", any(p.startswith("filtered: its allowlist line gives no real reason") for p in got), got)
        (root / ALLOW).write_text(allow + "local orphan a wall-clock budget, run by `just load-gate` only\ngap commented could run in CI; no job does yet\n", encoding="utf-8")

        spec("listed-gallery", 'test("a", async () => {});')
        got = run()
        expect("a GALLERY_SPECS spec with no gate state fails", any(p.startswith("listed-gallery: in GALLERY_SPECS but tags no gate()") for p in got), got)
        (root / VISUAL / "listed-gallery.spec.ts").unlink()
        got = run()
        expect("a GALLERY_SPECS name with no spec fails", any(p.startswith("listed-gallery: in GALLERY_SPECS but there is no") for p in got), got)
        spec("listed-gallery", 'test("a", gate("01-a"), async () => {});')

        (root / WORKFLOWS / "ci.yml").write_text("jobs: {}\n", encoding="utf-8")
        got = run()
        expect("with no CI step running the config, a listed gate spec is an orphan", any(p.startswith("listed-gallery: run by no CI job") for p in got), got)

    # H28: a baseline nothing compares fails; so does a record line with no file.
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        base = root / BASELINES
        (base / "linux/gallery/01-a").mkdir(parents=True)
        for name in ("linux/home-dark.png", "linux/gallery/01-a/a-dark.png"):
            (base / name).write_bytes(b"png")
        got = baseline_problems(root)
        expect("baselines with no record fail", len(got) == 1 and "is missing" in got[0], got)
        (root / RECORD).write_text(RECORD_HEAD + "linux/home-dark.png\nlinux/gallery/01-a/a-dark.png\n", encoding="utf-8")
        expect("every baseline in the record passes", baseline_problems(root) == [], baseline_problems(root))
        (base / "linux/gallery/01-a/stale-light.png").write_bytes(b"png")
        got = baseline_problems(root)
        expect("a baseline nothing compares fails", any(p.startswith(f"{BASELINES}/linux/gallery/01-a/stale-light.png: no gate test compares") for p in got), got)
        (base / "linux/gallery/01-a/stale-light.png").unlink()
        (base / "linux/home-dark.png").unlink()
        got = baseline_problems(root)
        expect("a record line with no baseline fails", any("lists linux/home-dark.png, but there is no such baseline" in p for p in got), got)
        (base / "linux/home-dark.png").write_bytes(b"png")

        def report(*names: str) -> Path:
            ann = [{"type": "baseline", "description": n} for n in names]
            data = {"suites": [{"specs": [{"tests": [{"annotations": [], "results": [{"annotations": ann[:1]}]}]}],
                                "suites": [{"specs": [{"tests": [{"annotations": ann[1:], "results": []}]}]}]}]}
            path = root / f"report-{len(names)}.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            return path

        both = report("linux/home-dark.png", "linux/gallery/01-a/a-dark.png")
        expect("a whole run that compared the record passes", check_report(root, both, False) == [], check_report(root, both, False))
        one = report("linux/home-dark.png")
        got = check_report(root, one, False)
        expect("a record line the run didn't compare fails", any(p.startswith("linux/gallery/01-a/a-dark.png: listed in") for p in got), got)
        three = report("linux/home-dark.png", "linux/gallery/01-a/a-dark.png", "linux/new-light.png")
        got = check_report(root, three, False)
        expect("a compared baseline the record lacks fails", any(p.startswith("linux/new-light.png: the run compared it") for p in got), got)
        expect("an empty report fails", check_report(root, report(), False) != [], check_report(root, report(), False))
        expect("--write retakes the record", check_report(root, one, True) == [] and read_record(root) == {"linux/home-dark.png"}, read_record(root))

    expect("GALLERY_SPECS parsing skips comments", gallery_specs(config) == {"listed-gallery"}, gallery_specs(config))
    expect("filters skip options and their values", playwright_filters('playwright test -c x.ts home --grep "a b" --shard=1/4 "$@"') == ["home"],
           playwright_filters('playwright test -c x.ts home --grep "a b" --shard=1/4 "$@"'))
    if failures:
        return 1
    print("visual-specs: selftest ok")
    return 0


def main() -> int:
    if "--selftest" in sys.argv:
        return selftest()
    if "--report" in sys.argv:
        at = sys.argv.index("--report")
        if at + 1 >= len(sys.argv):
            print("usage: scripts/visual_specs_check.py --report <visual-gate.json> [--write]")
            return 2
        problems = check_report(ROOT, Path(sys.argv[at + 1]), "--write" in sys.argv)
        for problem in problems:
            print(f"visual-baselines: {problem}")
        if problems:
            return 1
        print(f"visual-baselines: {'wrote' if '--write' in sys.argv else 'the run matches'} {RECORD} ({len(read_record(ROOT) or ())} baselines)")
        return 0
    problems, tally = check(ROOT)
    for problem in problems:
        print(f"visual-specs: {problem}")
    if problems:
        return 1
    total = sum(tally.values())
    print(f"visual-specs: {total} specs: {tally['gallery']} compared by the gallery gate, {tally['regression']} by the regression gate, "
          f"{tally['named']} named by a CI step; {tally['local']} local by design and {tally['gap']} known gaps ({ALLOW}); "
          f"{len(baseline_files(ROOT))} baselines, each in the gate's record ({RECORD})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
