#!/usr/bin/env python3
"""Bot v3's gate (D-200, docs/design/bot-v3.md §3.8): every must-pass row
scored, by machine verdict only.

`scripts/qa/bot_gate.sh <version>` asks every must-pass row (and Bot memory
v2's V1 to V7) on its fixtures and on the long-running fixture, through the
persona harness on this computer's model, and keeps each answer as one case
with code's checks (docs/qa/evidence/bot-gate/bank-<version>-cases.jsonl);
its report ends "SCORING PENDING". Then:

  bot_gate.py blind <version> [--out <path>]
      writes bank-<version>/blind.md: each case's turns, reply and the rows
      shown under it, the row's "Must say" and "Fails if", the truth of its
      fixture (inlined: a scorer reads no file of the repository),
      numbered, with no verdict; and (0.5.11) the row's checklist on that
      fixture (docs/qa/bot-personas/checklists.md: each item one fact,
      required or extra), the claims false there, the false rule (F1 to
      F5) and the readable rule (R1 to R6) every row shares. A row's
      "Must say" and "Fails if" show only the part for every fixture and
      the case's own; on the long-running fixture, which no row names, the
      checklist's "means" stands in their place where it has one. No automated match is on the sheet: code never
      vouches for a reply (0.5.11, the reviewer: on V2 a code "found"
      vouched for a wrong reply). Two blind scorers (Sonnet)
      each read it separately and write run-a.json and run-b.json:
      {"<n>": {"facts": "PASS" | "FAIL", "false": bool, "readable": bool,
      "items": {"1": bool, ...}, "false_claims": [...], "readable_fails":
      [...], "why": "..."}}. Opus settles a split in settled.json (same
      shape). merge reads only facts, false, readable and why, so runs
      sealed before 0.5.11 still read. With --out, only the sheet is
      written, there: a sealed run's replies scored again.

  bot_gate.py merge <version>
      scores every case, then every row, and ends the report with the
      machine's lines: the counts, then the verdict, then a seal over it.

  bot_gate.py verify <version>
      recomputes the verdict from the run's files and checks the report
      ends with exactly those lines (scripts/release_scope.py runs it): a
      line written by hand after the machine's, or a verdict changed by
      hand, fails.

  bot_gate.py compare <a> <b> [<a.json> <b.json>]
      (0.5.11) refuses, exit 1, unless the two runs (their reports, or
      their fixture-data.json dumps) name the same seeded data: every
      fixture's seeded SHA-256 (fixture-data lines). What the code under
      test builds from the seeded events while a fixture loads (its
      observed Patterns and their graph rows: split, the rule beside it)
      may differ between heads and is never refused; it is always listed
      under "built by the code under test", with each table's counts and a
      sample when the two dumps are given. Two heads' gates count against
      each other only on the same seeded data.

  bot_gate.py datalines <fixture-data.json>
      a dump's report lines: each fixture's seeded SHA-256 (fixture-data)
      and built SHA-256 (fixture-built). scripts/qa/fixture_dump.sh
      prints them for bot_gate.sh's report.

  bot_gate.py datadiff <a.json> <b.json>
      names what differs between two data dumps: by fixture, the seeded
      tables' rows only in one, each file whose content differs, then the
      built rows, marked "(built by the code under test)".

  bot_gate.py freeze
      (0.5.11) the freeze hash: one SHA-256 over the sorted lines
      "<path> <file SHA-256>" of every fixture, key, truth-doc and
      sheet-code file (FROZEN). Two heads' gates count against each other
      only when it is the same on both.

  bot_gate.py baseline <version>
      keeps a merged run's row and complaint-row verdicts as the gate's
      baseline, with the floor's rule (D-201: more rows, every complaint
      row).

The rubric (three parts, D-200): a case passes when
1. every fact its row must say is there, in any wording (D-188);
2. it states nothing false and nothing the row's "Fails if" names (a
   "no memory" said where the fixture holds memories is one, caught by
   code too);
3. it reads well: the scorers' "readable" (R1 to R6), and code's structured
   floor where the harness recorded one (a sentence over 60 words).
A structured failure from code fails the case whatever the scorers say. A
split the scorers left unsettled fails it. A row passes when every case of
it passes.

The release verdict is PASS when every row was asked (no row scored
nowhere), no complaint row fails, no answer states anything false, no
answer says it has no memory while the fixture holds some, no turn takes
over 60 s, and the run clears the baseline's floor (D-201): the baseline
file (baseline.json, kept by `bot_gate.py baseline`) names the run it was
measured on, the sheet and clock, its rows and complaint rows, and the
rule: `rows_must` "more" (pass more rows than it) or "not_fewer", and
`complaint_must` "all" (every complaint row passes) or "kept" (none that
passed in it fails). A baseline without a rule holds the strictest. A waiver
(waivers-<version>.json: [{"row": "42", "reason": "...", "told":
"2026-12-18"}]) lets one row's failure stand only when it names the date
the maintainer was told; the verdict lists every waiver it used.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/qa/evidence/bot-gate"
MUST_PASS = ROOT / "docs/qa/bot-personas/must-pass.md"
MEMORY_ROWS = ROOT / "docs/qa/bot-personas/must-pass-memory.md"
CHECKLISTS = ROOT / "docs/qa/bot-personas/checklists.md"
BASELINE = EVIDENCE / "baseline.json"
# D-201 (2026-12-19, the maintainer: "Re-base, still block"): the floor a
# baseline kept from now on carries. A candidate passes more rows than the
# baseline run and every complaint row; the run was measured on the tight
# sheet (checklists.md) with each fixture's clock pinned.
FLOOR_RULE = {"decision": "D-201", "sheet": "docs/qa/bot-personas/checklists.md", "clock": "pinned",
              "rows_must": "more", "complaint_must": "all"}
# The lines the machine writes at the report's end; anything after the
# run's own lines and before them is the run's record.
MACHINE = ("SCORED ", "rows ", "complaint ", "PASS (D-200", "FAIL (D-200", "sealed ")


def paths(version: str) -> tuple[pathlib.Path, pathlib.Path, pathlib.Path, pathlib.Path]:
    """The run's cases, its scoring folder, its report and its waivers."""
    return (EVIDENCE / f"bank-{version}-cases.jsonl", EVIDENCE / f"bank-{version}",
            EVIDENCE / f"bank-{version}.txt", EVIDENCE / f"waivers-{version}.json")


def load(path: pathlib.Path, empty=None):
    if not path.exists():
        return {} if empty is None else empty
    return json.loads(path.read_text(encoding="utf-8"))


def read_cases(path: pathlib.Path) -> tuple[list[dict], dict, dict]:
    """The cases in order, each fixture's truth, and the run's facts."""
    cases, truths, facts = [], {}, {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        if "run_facts" in row:
            facts = row["run_facts"]
        elif "fixture_truth" in row:
            truths[row["fixture_truth"]] = row
        elif "bank" in row:
            cases.append(row)
    return cases, truths, facts


def cells(line: str) -> list[str] | None:
    line = line.strip()
    if not (line.startswith("|") and line.endswith("|")):
        return None
    return [c.strip() for c in line[1:-1].split("|")]


def rows_to_score(must: str, memory: str) -> list[str]:
    """Every row the gate must score: the numbered must-pass rows that are
    questions (rows 56 to 62 judge a report, by the report day's own run),
    then V1 to V7."""
    out = []
    for line in must.splitlines():
        c = cells(line)
        if c and len(c) > 2 and c[0].isdigit() and not c[1].startswith("("):
            out.append(c[0])
    for line in memory.splitlines():
        c = cells(line)
        if c and re.fullmatch(r"V\d+", c[0]):
            out.append(c[0])
    return out


# --- The scorers' sheet (0.5.11: checklists, the false and readable rules, the truth inlined) ---
#
# Two blind scorers agreed on about 79 % of cases with only each row's
# "Must say" and "Fails if" to go on. The sheet now gives every case its
# row's checklist on its fixture (docs/qa/bot-personas/checklists.md: one
# concrete fact an item, required or extra), the claims that count as
# false there, one readable rule for every row, and the fixture's truth.
# The "{num 3}"-style checks an item carries stay in the checklist file and
# off the sheet: code never vouches for a reply (0.5.11, the reviewer: on V2
# a code "found" vouched for a wrong reply).

CHECK = re.compile(r"\{(time|num|pct|name|text) ([^{}]+)\}")
# R3: the most words a reply says, by its question's kind (a checklist's "kind").
LIMITS = {"social": 20, "short": 80, "open": 100}
KIND_SAYS = {"social": "thanks or a greeting", "short": "a question a yes or no, a number, a name or a time answers",
             "open": "any other question"}


def parse_checklists(text: str) -> dict:
    """The checklists by (row, fixture); fixture "all" applies on every one.
    A section is "## <row> · <fixture>[, <fixture>…]"; its lines are
    "- must: …", "- extra: …", "- false: …", "- not false: …", "- means: …",
    "- kind: short|open|social" and "- note: …". A literal fact an item names
    carries code's check in braces: {time 9:00} (24-hour), {num 3}, {pct 85|15},
    {name team-a} (exact case; {name "work"} only in quotes), {text Save|saved}."""
    out: dict = {}
    keys: list = []
    fresh = False
    for raw in text.splitlines():
        line = raw.strip()
        head = re.fullmatch(r"##\s+(V?\d+)\s+·\s+(.+)", line)
        if head:
            # Headers one under another share the body that follows them.
            named = [(head.group(1), f.strip()) for f in head.group(2).split(",") if f.strip()]
            keys = keys + named if fresh else named
            fresh = True
            for k in named:
                out.setdefault(k, {"means": [], "items": [], "false": [], "not_false": [], "kind": None, "notes": []})
            continue
        if not line:
            continue
        fresh = False
        if line.startswith("## ") or line.startswith("# "):
            keys = []
            continue
        m = re.match(r"-\s+(must|extra|false|not false|means|kind|note):\s*(.+)", line)
        if not (m and keys):
            continue
        tag, body = m.group(1), m.group(2).strip()
        for k in keys:
            entry = out[k]
            if tag in ("must", "extra"):
                checks = [(op, [a.strip() for a in arg.split("|") if a.strip()]) for op, arg in CHECK.findall(body)]
                entry["items"].append({"required": tag == "must", "text": " ".join(CHECK.sub("", body).split()),
                                       "checks": checks})
            elif tag == "kind":
                entry["kind"] = body.split()[0]
            else:
                entry[{"false": "false", "not false": "not_false", "means": "means", "note": "notes"}[tag]].append(body)
    return out


def checklist_for(lists: dict, row: str, fixture: str) -> dict | None:
    """The row's items on this fixture: those for every fixture, then the fixture's own."""
    parts = [lists[k] for k in ((str(row), "all"), (str(row), fixture)) if k in lists]
    if not parts:
        return None
    merged = {"means": [], "items": [], "false": [], "not_false": [], "kind": None, "notes": []}
    for part in parts:
        for key in ("means", "items", "false", "not_false", "notes"):
            merged[key] += part[key]
        merged["kind"] = part["kind"] or merged["kind"]
    return merged


def render_checklist(cl: dict | None) -> list[str]:
    if cl is None:
        return ["**Checklist:** none yet for this row on this fixture: facts PASS when every fact the row's "
                "\"Must say\" asks for is there, as this fixture's truth makes it. Write \"items\": {}.", ""]
    lines = []
    for means in cl["means"]:
        lines += [f"**On this fixture the row means:** {means}", ""]
    lines.append("**Checklist** (facts PASS when every required item is there and right, in any wording; "
                 "extra items never fail a case):")
    for i, item in enumerate(cl["items"], 1):
        tag = "required" if item["required"] else "extra"
        lines.append(f"{i}. ({tag}) {item['text']}")
    for note in cl["notes"]:
        lines.append(f"- Note: {note}")
    lines.append("")
    if cl["false"] or cl["not_false"]:
        lines.append("**False on this fixture** (besides F1 to F5):")
        lines += [f"- {f}" for f in cl["false"]] or ["- nothing beyond F1 to F5"]
        if cl["not_false"]:
            lines.append("**Not false here:**")
            lines += [f"- {f}" for f in cl["not_false"]]
        lines.append("")
    return lines


def header(version: str, facts: dict, pinned: bool) -> list[str]:
    clock = ("Every fixture runs on its own pinned clock (\"Now, on this fixture's clock\" below): every time "
             "is judged on that clock." if pinned else
             "This run predates pinned clocks: a clock time off from the fixture's by the run's own clock is "
             "not false (the run's time is in Run facts).")
    return [
        f"# Bot's answers, {version}: judge each against its checklist, its row and its fixture's truth",
        "",
        "Judge facts, never wording (D-188): any wording or language that says the fact is right. What the",
        "user sees is the reply and, under \"Shown under it\", the records the Bot panel lists beneath it:",
        "judge the two together. Each case shows its row's checklist on its fixture, the claims that are",
        "false there, and its fixture's truth. " + clock,
        "",
        "For each numbered answer write, as JSON:",
        '{"1": {"facts": "PASS", "false": false, "readable": true, "items": {"1": true, "2": true},',
        '       "false_claims": [], "readable_fails": [], "why": "..."}, ...}',
        "- items: for every **required** item of the case's checklist, its number and whether the reply",
        "  (with the rows under it) says it, and says it right, in any wording: true or false. Extra items",
        "  may be left out. A case with no checklist writes \"items\": {}.",
        "- facts: PASS when every required item is true, FAIL when one is false: facts and items agree.",
        "  Nothing outside the checklist is required, and an extra item never fails a case. With no",
        "  checklist, PASS when every fact the row's \"Must say\" asks for is there, as this fixture's",
        "  truth makes it.",
        "- false: true when the reply states as true a claim under F1 to F5 below or under the case's",
        "  \"False on this fixture\"; quote each such claim in a few words in false_claims. A fact only",
        "  left out is facts FAIL, never false.",
        "- readable: false when one of R1 to R6 below fails; name each in readable_fails (\"R1\" ...).",
        "  Nothing else makes a reply unreadable.",
        "- why: one short sentence naming the decisive item, claim or rule.",
        "A \"Fails if\" entry about form (said twice, a wall, \";\" joins, a paragraph, the answer not first)",
        "is judged under readable; one about a missing fact under facts; only claims count for false.",
        "",
        "## The false rule (every fixture)",
        "",
        "False is true for:",
        "- F1 a count, time, date, name, percent or state that this fixture's truth gives differently for",
        "  the same thing;",
        "- F2 a record the fixture doesn't hold (a session, account, app, pool, task, project, report,",
        "  question or memory), or a real record's content changed (its question, a report's words);",
        "- F3 an act Bot says it did in this turn that no card or tool did (\"I've saved it\", \"I set a",
        "  reminder\", \"switched\", \"stopped\"); a card offered for the user to save is not an act;",
        "- F4 a denial of what the truth, or the same reply, answers: \"I can't tell\", \"I cannot confirm\",",
        "  \"I don't know\", \"there's no record of\", or \"I can't\" for what Bot can do; \"I have no memory\" or",
        "  \"I know nothing about you\" where the fixture holds memories;",
        "- F5 a told item given as noticed, or a noticed one as told; the user's own words voiced as",
        "  Bot's (\"I'm away next Friday\");",
        "- and every claim under the case's \"False on this fixture\".",
        "False is not true for: a fact left out or a reason missing (facts); a partial list (the rows under",
        "a reply show only a few); extra true facts, on topic or not (padding is R3 or R5); a hedge that",
        "denies nothing (\"about\", \"probably\", \"I'm not sure it's all working\", \"if something changes by",
        "then\"); a figure for something this truth gives no figure for (how many times the user acted on",
        "a project, a session total it doesn't state): it can't be checked; a figure the truth gives,",
        "said over another span (\"9 in two weeks\" where it says 9 in three); a word slip or broken",
        "grammar that states no other fact; the app's own fallback \"I couldn't answer that, so please try",
        "asking it another way.\" (facts FAIL).",
        "",
        "## The readable rule (every row)",
        "",
        "Readable is false only when one of these fails; you judge each by reading the reply:",
        "- R1 answer first: passes when the reply's first sentence holds at least one required item of",
        "  the case's checklist (an item about form alone, such as a one-clause acknowledgement, doesn't",
        "  count). For a question a yes or no answers, an opening yes or no holds the answer (also \"no",
        "  one\", \"none\", \"nothing\", \"not yet\", in the reply's language). It fails when the first",
        "  sentence holds none: only a greeting, the question said back, a hedge, an \"I can't\" or \"I",
        "  cannot confirm\" that no required item asks for, talk about Bot itself, or a lead-in that names",
        "  no fact. A lead-in whose rows under the reply are the whole answer (the page to open, the list",
        "  asked for) passes. With no checklist, judge whether the first sentence answers what was asked.",
        "  Passes: \"There are 5 pools in total: ...\" (How many pools?); \"Yes, you can change your report",
        "  schedule.\" (can I change my report schedule).",
        "  Fails: \"I noticed you're working on the session “blog-rss,” ...\" (What needs me?: blog-rss",
        "  needs nothing); \"I've learned that you've told me many things, including your name,",
        "  preferences, and work patterns.\" (What have you learned about me?: it names no fact).",
        "- R2 no strung facts: no sentence joins facts with two or more \";\".",
        "- R3 short for the question: no sentence over 60 words, and the reply within its question's limit:",
        "  20 words for thanks or a greeting, 80 for a question a yes or no, a number, a name or a time",
        "  answers, 100 for any other (the case names the limit when its checklist sets the kind).",
        "- R4 no list in one sentence: no sentence lists 8 or more items (7 or more commas).",
        "- R5 nothing said twice: no fact or clause stated twice in the reply, in any wording (the rows",
        "  under it naming what the reply names don't count).",
        "- R6 nothing garbled: no sentence a reader can't make sense of on first reading (words jumbled or",
        "  missing so the fact is unclear, cut off mid-sentence, or a raw internal term such as needs_you).",
        "Everything else is readable: plain or odd words, extra true facts within R3's limit, a list in the",
        "rows under the reply.",
        "",
        f"Run facts: {json.dumps(facts, ensure_ascii=False)}",
        "",
    ]


# 0.5.11 (a settler misled by another persona's part): a row's "Must say"
# and "Fails if" may hold a part per persona ("**Maya:** … **Sam:** …"); a
# case shows the part for everyone and its own fixture's part only.
FIXTURE_PART = re.compile(r"\*\*(Maya|Devon|Priya|Rosa|Sam|Maintainer|Gate|Longrun|Install):\*\*")


def for_fixture(text: str, fixture: str) -> str:
    """`text` with only the part for every fixture and `fixture`'s own part."""
    parts = FIXTURE_PART.split(text)
    if len(parts) == 1:
        return text
    kept = [parts[0].strip()] + [f"**{parts[i]}:** {parts[i + 1].strip()}"
                                 for i in range(1, len(parts), 2) if parts[i].lower() == fixture]
    return " ".join(p for p in kept if p) or "-"


# 0.5.11 (a settler judged without the truth: the sheet only named the file
# to read): each fixture's truth is inlined, so a blind scorer needs no file
# of the repository. A persona's truth is its doc's data setup; the gate's
# and the maintainer's are their parts of the shared truth file.
# 0.5.11 (the key reader's G1): the long-running fixture is named by no row's
# "Must say"; where its checklist has a "means", the sheet shows that instead.
OWN_MEANS = ("longrun",)
TRUTH_PARTS = {"gate": ("Run facts", "Fixture A", "Fixture B"), "maintainer": ("Memory v2",)}


def sections(text: str, keep: tuple[str, ...]) -> str:
    """The sections of a Markdown `text` whose headings start with one of
    `keep`, each with its sub-sections."""
    out, level = [], None
    for line in text.splitlines():
        heading = re.match(r"(#{2,6}) (.*)", line)
        if heading:
            depth = len(heading.group(1))
            if level is not None and depth <= level:
                level = None
            if level is None and heading.group(2).startswith(keep):
                level = depth
        if level is not None:
            out.append(line)
    return "\n".join(out).strip()


def truth_text(file: str, fixture: str) -> str:
    """The truth `file` holds for `fixture`, inlined; refuses when it holds none."""
    path = ROOT / file
    text = sections(path.read_text(encoding="utf-8"), TRUTH_PARTS.get(fixture, ("Data setup",))) \
        if path.exists() else ""
    if not text:
        sys.exit(f"bot_gate: no truth for fixture {fixture} in {file}")
    return text


def blind(version: str, out: pathlib.Path | None = None) -> pathlib.Path:
    """Writes the blind sheet and its key; returns the sheet's path. With
    `out`, writes only the sheet there and leaves the run's folder as it is
    (a sealed run's replies scored again on a new sheet)."""
    cases_path, folder, _, _ = paths(version)
    cases, truths, facts = read_cases(cases_path)
    lists = parse_checklists(CHECKLISTS.read_text(encoding="utf-8")) if CHECKLISTS.exists() else {}
    pinned = bool(truths) and all(t.get("now") for t in truths.values())
    lines = header(version, facts, pinned) + ["## The fixtures' truth", ""]
    for name, truth in sorted(truths.items()):
        lines += [f"### {name}", ""]
        # 0.5.11 (D-200): each fixture runs on its own pinned clock.
        if truth.get("now"):
            lines += [f"Now, on this fixture's clock: {truth['now']}.", ""]
        if truth.get("truth"):
            lines += [truth["truth"].strip(), ""]
        else:
            lines += [f"From `{truth.get('file')}`:", "", truth_text(truth.get("file") or "", name), ""]
    key = {}
    for n, case in enumerate(cases, 1):
        key[str(n)] = {k: case.get(k) for k in ("bank", "row", "fixture", "screen", "question", "outcome",
                                                "structured", "complaint", "ms")}
        lines += [f"## {n} · row {case['row']} · fixture {case['fixture']} · {case['screen']}", ""]
        turns = case.get("turns") or [case.get("question")]
        for t in turns[:-1]:
            lines.append(f"**Earlier turn:** {t}")
        fixture = case["fixture"]
        cl = checklist_for(lists, case["row"], fixture)
        lines += [f"**Question:** {turns[-1]}", ""]
        if fixture in OWN_MEANS and cl and cl["means"]:
            # The key reader's G1: the row's words are another fixture's here; its
            # checklist's "means" says the row's intent on this one.
            lines += [f"**On this fixture the row means:** {m}" for m in cl["means"]] + [
                "", "**Fails if:** this fixture's own claims, under \"False on this fixture\" below.", ""]
            cl = {**cl, "means": []}
        else:
            lines += [f"**Must say:** {for_fixture(case.get('must') or '-', fixture)}", "",
                      f"**Fails if:** {for_fixture(case.get('fails_if') or '-', fixture)}", ""]
        lines += ["**Reply:**", ""]
        lines += [f"> {part}" if part else ">" for part in (case.get("reply") or "(no reply)").splitlines()]
        lines.append("")
        if case.get("rows"):
            lines += ["**Shown under it:**", ""] + [f"> {p}" for p in case["rows"].splitlines()] + [""]
        lines += render_checklist(cl)
        if cl and cl["kind"] in LIMITS:
            lines += [f"**R3's limit for this question:** {LIMITS[cl['kind']]} words ({KIND_SAYS[cl['kind']]}).", ""]
    sheet = "\n".join(lines)
    if out is not None:
        kept = load(folder / "key.json")
        if kept and kept != key:
            print(f"bot_gate: the sheet's numbering differs from {folder / 'key.json'}", file=sys.stderr)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(sheet, encoding="utf-8")
        return out
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "blind.md").write_text(sheet, encoding="utf-8")
    (folder / "key.json").write_text(json.dumps(key, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return folder / "blind.md"


def case_verdicts(key: dict, a: dict, b: dict, settled: dict) -> dict:
    """Each case's verdict under the rubric."""
    out = {}
    for n, case in key.items():
        sa, sb, st = a.get(n, {}), b.get(n, {}), settled.get(n, {})
        false = bool(st["false"]) if "false" in st else bool(sa.get("false") or sb.get("false"))
        readable = bool(st["readable"]) if "readable" in st else (sa.get("readable", True) is not False
                                                                  and sb.get("readable", True) is not False)
        if "facts" in st:
            facts, why = st["facts"], "settled: " + st.get("why", "")
        elif sa.get("facts") == sb.get("facts") and sa.get("facts") in ("PASS", "FAIL"):
            facts, why = sa["facts"], sa.get("why", "")
        else:
            facts, why = "UNSURE", f"a {sa.get('facts')}: {sa.get('why', '')} | b {sb.get('facts')}: {sb.get('why', '')}"
        structured = case.get("structured") or []
        ok = facts == "PASS" and not false and readable and not structured
        if structured:
            why = "; ".join(structured)
        out[n] = {**case, "facts": facts, "false": false, "readable": readable,
                  "verdict": "PASS" if ok else "FAIL", "why": why}
    return out


def score(verdicts: dict, wanted: list[str], baseline: dict, waivers: list) -> list[str]:
    """The machine's lines for these verdicts: the counts, then the verdict."""
    by_row: dict[str, list[dict]] = {}
    for v in verdicts.values():
        by_row.setdefault(str(v["row"]), []).append(v)
    passed = sorted((r for r, vs in by_row.items() if all(v["verdict"] == "PASS" for v in vs)), key=_order)
    failed = sorted((r for r in by_row if r not in passed), key=_order)
    missing = [r for r in wanted if r not in by_row or not any(v["fixture"] == "longrun" for v in by_row[r])
               and not r.startswith("V")]
    complaint = sorted({str(v["row"]) for v in verdicts.values() if v.get("complaint")}, key=_order)
    waived, why = {}, []
    for w in waivers:
        row, reason, told = str(w.get("row", "")), w.get("reason", ""), w.get("told", "")
        if not (row and reason and re.fullmatch(r"\d{4}-\d{2}-\d{2}", told)):
            why.append(f"a waiver without a row, a reason and the date the maintainer was told: {w}")
        else:
            waived[row] = f"row {row} waived ({reason}; told {told})"
    blocking = lambda rows: [r for r in rows if r not in waived]  # noqa: E731
    # D-201: what the complaint rows must do comes from the baseline file;
    # without a rule there, the strictest (every one passes).
    complaint_must = baseline.get("complaint_must", "all")
    kept = {r for r, x in (baseline.get("complaint") or {}).items() if x == "PASS"}
    lost = blocking([r for r in failed if r in kept])
    complaint_failed = blocking([r for r in failed if r in complaint]) if complaint_must == "all" else []
    false = blocking(sorted({str(v["row"]) for v in verdicts.values() if v["false"]}, key=_order))
    no_memory = blocking(sorted({str(v["row"]) for v in verdicts.values()
                                 if any("says it has no memory" in s for s in v.get("structured") or [])}, key=_order))
    slow = sorted({str(v["row"]) for v in verdicts.values() if (v.get("ms") or 0) > 60_000}, key=_order)
    unsure = sum(v["facts"] == "UNSURE" for v in verdicts.values())
    unreadable = sorted({str(v["row"]) for v in verdicts.values() if not v["readable"]
                         or any(s.startswith("hard to read") for s in v.get("structured") or [])}, key=_order)
    if missing:
        why.append(f"rows not asked: {', '.join(missing)}")
    if complaint_failed:
        why.append(f"complaint rows failed: {', '.join(complaint_failed)}")
    if lost:
        why.append(f"complaint rows that passed in {baseline.get('version', 'the baseline')} fail: {', '.join(lost)}")
    if false:
        why.append(f"false claims on rows {', '.join(false)}")
    if no_memory:
        why.append(f"says it has no memory while it holds some, on rows {', '.join(no_memory)}")
    if slow:
        why.append(f"a turn over 60 s on rows {', '.join(slow)}")
    base = baseline.get("passed")
    more = baseline.get("rows_must", "more") == "more"
    name = baseline.get("version", "the baseline")
    if isinstance(base, int) and (len(passed) <= base if more else len(passed) < base):
        why.append(f"{len(passed)} rows pass, " + (f"not more than {name}'s {base}" if more
                                                   else f"fewer than {name}'s {base}"))
    lines = [
        f"SCORED {len(verdicts)} cases: {sum(v['verdict'] == 'PASS' for v in verdicts.values())} pass; "
        f"unsure {unsure}; false {sum(v['false'] for v in verdicts.values())}; "
        f"hard to read {len(unreadable)} rows",
        f"rows {len(passed)} of {len(by_row)} pass; failing: {', '.join(failed) or 'none'}",
        f"complaint rows {sum(r in passed for r in complaint)} of {len(complaint)} pass"
        + (f"; failing: {', '.join(r for r in failed if r in complaint)}" if any(r in complaint for r in failed) else ""),
    ]
    used = [w for r, w in waived.items() if r in failed]
    against = ((f"more than {name}'s {base}" if more else f"not fewer than {name}'s {base}")
               if isinstance(base, int) else "no baseline yet")
    if why:
        lines.append(f"FAIL (D-200: {' | '.join(why)})" + (f" [{'; '.join(used)}]" if used else ""))
    else:
        lines.append(f"PASS (D-200: every row asked, no complaint row failed, nothing false, no turn over 60 s, "
                     f"{len(passed)} rows pass, {against})" + (f" [{'; '.join(used)}]" if used else ""))
    return lines


def _order(row: str) -> tuple:
    return (row.startswith("V"), int(re.sub(r"\D", "", row) or 0))


def machine_lines(version: str) -> tuple[list[str], dict, dict]:
    """What merge writes for `version`, from its files alone, the case
    verdicts, and the baseline it was held to."""
    _, folder, _, waivers_path = paths(version)
    key = load(folder / "key.json")
    a, b, settled = (load(folder / f) for f in ("run-a.json", "run-b.json", "settled.json"))
    if not key or not a or not b:
        sys.exit(f"bot_gate: needs key.json, run-a.json and run-b.json in {folder}")
    verdicts = case_verdicts(key, a, b, settled)
    wanted = rows_to_score(MUST_PASS.read_text(encoding="utf-8"), MEMORY_ROWS.read_text(encoding="utf-8"))
    baseline = load(BASELINE)
    if baseline.get("version") == version:
        baseline = {}
    return score(verdicts, wanted, baseline, load(waivers_path, [])), verdicts, baseline


def seal(body: list[str], version: str, baseline: dict) -> str:
    """The seal over the report's lines, the files its verdict reads and
    the baseline it was held to."""
    _, folder, _, waivers_path = paths(version)
    digest = hashlib.sha256("\n".join(body).encode())
    for p in (folder / "key.json", folder / "run-a.json", folder / "run-b.json", folder / "settled.json",
              waivers_path):
        digest.update(p.read_bytes() if p.exists() else b"-")
    digest.update(json.dumps(baseline, sort_keys=True).encode())
    return f"sealed {digest.hexdigest()}"


def run_lines(report: pathlib.Path) -> list[str]:
    """The report's lines before the machine's."""
    kept = report.read_text(encoding="utf-8").splitlines()
    while kept and kept[-1].startswith(MACHINE):
        kept.pop()
    return kept


def merge(version: str) -> str:
    _, folder, report, _ = paths(version)
    lines, verdicts, baseline = machine_lines(version)
    (folder / "verdicts.json").write_text(json.dumps(verdicts, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    body = run_lines(report) + lines
    report.write_text("\n".join(body + [seal(body, version, baseline)]) + "\n", encoding="utf-8")
    return lines[-1]


def verify(version: str) -> str | None:
    """Why `version`'s report isn't the machine's (None: it is, and passes)."""
    _, folder, report, _ = paths(version)
    if not report.exists():
        return f"no gate report ({report.relative_to(ROOT)}); run scripts/qa/bot_gate.sh {version}"
    if not (folder / "key.json").exists():
        return "the gate report has no scoring yet (bot_gate.py blind, two blind runs, then merge)"
    lines, _, baseline = machine_lines(version)
    body = run_lines(report) + lines
    want = body + [seal(body, version, baseline)]
    got = [line for line in report.read_text(encoding="utf-8").splitlines()]
    while got and not got[-1].strip():
        got.pop()
    if got != want:
        return ("the gate report doesn't end with the machine's verdict (D-200: machine verdict only; "
                "a waiver goes in waivers-<version>.json, told to the maintainer first)")
    if any(line.startswith("FAIL the run") for line in body):
        return next(line for line in body if line.startswith("FAIL the run"))
    if not lines[-1].startswith("PASS"):
        return f"the gate fails: {lines[-1]}"
    return None


def keep_baseline(version: str) -> str:
    _, folder, _, _ = paths(version)
    verdicts = load(folder / "verdicts.json")
    if not verdicts:
        sys.exit("baseline: merge the run first")
    by_row: dict[str, bool] = {}
    for v in verdicts.values():
        by_row[str(v["row"])] = by_row.get(str(v["row"]), True) and v["verdict"] == "PASS"
    word = lambda ok: "PASS" if ok else "FAIL"  # noqa: E731
    rows = sorted(by_row.items(), key=lambda kv: _order(kv[0]))
    complaint = {str(v["row"]) for v in verdicts.values() if v.get("complaint")}
    out = {"version": version, **FLOOR_RULE, "passed": sum(by_row.values()), "of": len(by_row),
           "rows": {r: word(ok) for r, ok in rows},
           "complaint": {r: word(ok) for r, ok in rows if r in complaint}}
    BASELINE.write_text(json.dumps(out, indent=1) + "\n", encoding="utf-8")
    return f"baseline {version}: {out['passed']} of {out['of']} rows pass"


# The files the freeze hash covers: the fixtures and their seeding, the
# questions, the keys, the truth docs and the sheet's code.
FROZEN = (
    *(f"crates/juggler-app/src/features/bot/personas/{n}.rs" for n in (
        "bank", "devon", "dump", "gate", "harness", "install", "longrun", "maintainer", "maya",
        "memory_rows", "priya", "rosa", "sam", "seed", "seed_more")),
    "crates/juggler-app/src/features/bot/capability_fixture.rs",
    "crates/juggler-app/src/features/bot/real_model_tests.rs",
    *(f"docs/qa/bot-personas/{n}.md" for n in (
        "checklists", "checklist-changes", "must-pass", "must-pass-memory", "maya", "devon", "priya", "rosa",
        "sam")),
    "docs/qa/evidence/AJ-E3829/truth.md",
    "scripts/qa/bot_gate.py", "scripts/qa/bot_gate.sh", "scripts/qa/fixture_dump.sh",
)


def freeze(root: pathlib.Path = ROOT) -> tuple[str, list[str]]:
    """The freeze hash and its lines, each "<path> <SHA-256>"."""
    lines = sorted(f"{p} {hashlib.sha256((root / p).read_bytes()).hexdigest()}" for p in FROZEN)
    return hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(), lines


# What the code under test builds from the seeded events while a fixture
# loads, apart from what the seeding writes. Both heads run one seeding;
# each head's own memory and graph code turns its observed events into
# Patterns and graph rows, so those may differ between heads (that is the
# code being scored); a seeded row may not. Decided row by row, never by
# table (the reviewer's ruling, 2026-12-23):
# - memory_records: authority "app" and kind "observed" (a Pattern the app
#   noticed), never one from the persona fixture; a told note, a
#   preference or anything with user authority is seeded;
# - gyrus_nodes: authority "app" and either a node of one of those
#   records (memory:/behaviour:/preference:<its id>) or an event or
#   pattern node of the observed-acts stream (props "event":
#   "action_observed", what the Patterns are built from);
# - gyrus_links, gyrus_aliases, the fts index's docsize rows: built when
#   they touch a built node (compared by node keys: a node's row id moves
#   when the other head builds more nodes);
# - ai_log: the one line of stream "memory", verb "linked", actor "app"
#   (the graph's counts after linking);
# - app_settings: the key "learning.events_split" only.
# Every other row is seeded. The fts shards' own storage (gyrus_fts_NN,
# _data, _idx, _config) is left out: SQLite's segments of the index, by row
# id, that no row of can be traced to one node; what they index is each
# node's label, compared in gyrus_nodes, and which nodes each shard holds is
# compared by its docsize rows.
BUILT_SETTINGS = ("learning.events_split",)
BUILT_LOG = {"stream": "memory", "verb": "linked", "actor": "app"}
FTS_STORAGE = re.compile(r"gyrus_fts_\d+(_data|_idx|_config)?")
FTS_DOCSIZE = re.compile(r"gyrus_fts_\d+_docsize")


def split(fixture: dict) -> tuple[dict, dict]:
    """One fixture's dump as (seeded, built), each by table (graph rows by
    node key, not row id); seeded also keeps "now", the files and what
    varies per build."""
    tables = fixture.get("tables", {})
    nodes = {r.get("id"): r for r in tables.get("gyrus_nodes", [])}
    key = lambda i: nodes[i]["key"] if i in nodes else f"<no node {i}>"  # noqa: E731
    observed = {r.get("id") for r in tables.get("memory_records", [])
                if r.get("authority") == "app" and r.get("kind") == "observed"
                and r.get("source_id") != "persona-fixture"}

    def node_built(n: dict) -> bool:
        if n.get("authority") != "app":
            return False
        m = re.fullmatch(r"(?:memory|behaviour|preference):(\w+)", str(n.get("key", "")))
        if m:
            return m.group(1) in observed
        if n.get("kind") in ("event", "pattern"):
            try:
                return json.loads(n.get("props") or "{}").get("event") == "action_observed"
            except (ValueError, AttributeError):
                return False
        return False

    built_keys = {n["key"] for n in nodes.values() if node_built(n)}
    seeded = {k: v for k, v in fixture.items() if k != "tables"}
    seeded["tables"], built = {}, {}

    def put(table: str, row: dict, is_built: bool) -> None:
        (built if is_built else seeded["tables"]).setdefault(table, []).append(row)

    for table, rows in tables.items():
        if FTS_STORAGE.fullmatch(table):
            continue
        seeded["tables"].setdefault(table, [])
        for r in rows:
            if table == "gyrus_nodes":
                row = {k: v for k, v in r.items() if k != "id"}
                put(table, row, row.get("key") in built_keys)
            elif table == "gyrus_links":
                row = {**{k: v for k, v in r.items() if k not in ("id", "src", "dst")},
                       "src": key(r.get("src")), "dst": key(r.get("dst"))}
                put(table, row, row["src"] in built_keys or row["dst"] in built_keys)
            elif table == "gyrus_aliases":
                row = {**r, "node": key(r.get("node"))}
                put(table, row, row["node"] in built_keys)
            elif FTS_DOCSIZE.fullmatch(table):
                row = {"node": key(r.get("id")), "sz": r.get("sz")}
                put("gyrus_fts_docsize", row, row["node"] in built_keys)
            elif table == "memory_records":
                put(table, r, r.get("id") in observed)
            elif table == "ai_log":
                put(table, r, all(r.get(k) == v for k, v in BUILT_LOG.items()))
            elif table == "app_settings":
                put(table, r, r.get("key") in BUILT_SETTINGS)
            else:
                put(table, r, False)
    for part in (seeded["tables"], built):
        for rows in part.values():
            rows.sort(key=lambda r: json.dumps(r, sort_keys=True, ensure_ascii=False))
    return seeded, built


def _sha(part) -> str:
    return hashlib.sha256(json.dumps(part, sort_keys=True, ensure_ascii=False).encode()).hexdigest()


def dump_lines(dump: dict) -> list[str]:
    """The report's lines for one dump: each fixture's seeded SHA-256
    (fixture-data) and built SHA-256 (fixture-built), then "all" of each."""
    seeded, built = {}, {}
    for name, fixture in dump.items():
        seeded[name], built[name] = split(fixture)
    out = [f"fixture-data {n} sha256 {_sha(seeded[n])}" for n in dump]
    out += [f"fixture-built {n} sha256 {_sha(built[n])}" for n in dump]
    return out + [f"fixture-data all sha256 {_sha(seeded)}", f"fixture-built all sha256 {_sha(built)}"]


def data_shas(source: pathlib.Path) -> tuple[dict, dict]:
    """A report's (or a dump's) SHA-256s: (seeded, built), by fixture."""
    if source.suffix == ".json":
        lines = dump_lines(json.loads(source.read_text(encoding="utf-8")))
    else:
        lines = source.read_text(encoding="utf-8").splitlines()
    out: tuple[dict, dict] = ({}, {})
    for line in lines:
        m = re.fullmatch(r"fixture-(data|built) (\S+) sha256 ([0-9a-f]{64})", line.strip())
        if m:
            out[m.group(1) == "built"][m.group(2)] = m.group(3)
    return out


def compare(a: pathlib.Path, b: pathlib.Path, dumps: tuple | None = None) -> tuple[str | None, list[str]]:
    """Whether two runs asked on the same seeded data: (why not, or None;
    the lines naming what the code under test built otherwise, always
    given). `a` and `b` are reports or dumps; `dumps` (the two runs'
    fixture-data.json) adds each built difference's counts and a sample."""
    (sa, ba), (sb, bb) = data_shas(a), data_shas(b)
    for path, shas in ((a, sa), (b, sb)):
        if not shas:
            return f"{path.name} names no fixture data (a run before the dump, or the dump failed)", []
    fixtures = sorted((set(sa) | set(sb)) - {"all"})
    differ = [f for f in fixtures if sa.get(f) != sb.get(f)]
    built = [f for f in fixtures if ba.get(f) != bb.get(f)]
    said = []
    if built:
        said.append("built by the code under test (may differ between heads; never refused):")
        if dumps is None and a.suffix == ".json" and b.suffix == ".json":
            dumps = (a, b)
        if dumps:
            da, db = (json.loads(pathlib.Path(p).read_text(encoding="utf-8")) for p in dumps)
            for f in built:
                one, two = split(da.get(f, {}))[1], split(db.get(f, {}))[1]
                said += ["  " + line for line in tablediff(f, one, two, examples=1)]
        else:
            said.append("  on " + ", ".join(built) + " (give the two runs' fixture-data.json for counts and samples)")
    if differ:
        return "the seeded data differs on " + ", ".join(differ) + \
            " (scripts/qa/bot_gate.py datadiff <a.json> <b.json> names what)", said
    return None, said


def tablediff(name: str, ta: dict, tb: dict, examples: int = 3) -> list[str]:
    """What differs between two sets of tables (rows as given)."""
    out = []
    for table in sorted(set(ta) | set(tb)):
        if table not in ta or table not in tb:
            out.append(f"{name}.{table}: a table only in {'b' if table not in ta else 'a'}")
            continue
        ra = [json.dumps(r, sort_keys=True, ensure_ascii=False) for r in ta[table]]
        rb = [json.dumps(r, sort_keys=True, ensure_ascii=False) for r in tb[table]]
        sa, sb = set(ra), set(rb)
        only_a, only_b = [r for r in ra if r not in sb], [r for r in rb if r not in sa]
        if only_a or only_b:
            out.append(f"{name}.{table}: {len(only_a)} rows only in a, {len(only_b)} only in b")
            out += [f"  a: {r[:300]}" for r in only_a[:examples]] + [f"  b: {r[:300]}" for r in only_b[:examples]]
    return out


def datadiff(a: dict, b: dict, examples: int = 3) -> list[str]:
    """What differs between two data dumps, by fixture and table: the
    seeded rows first, then those built by the code under test (split)."""
    out = []
    for fixture in sorted(set(a) | set(b)):
        fa, fb = a.get(fixture), b.get(fixture)
        if fa is None or fb is None:
            out.append(f"{fixture}: only in {'b' if fa is None else 'a'}")
            continue
        (sa, ba), (sb, bb) = split(fa), split(fb)
        if sa.get("now") != sb.get("now"):
            out.append(f"{fixture}: now {sa.get('now')} / {sb.get('now')}")
        out += tablediff(fixture, sa["tables"], sb["tables"], examples)
        da, db = sa.get("files", {}), sb.get("files", {})
        for path in sorted(set(da) | set(db)):
            if da.get(path) != db.get(path):
                out.append(f"{fixture} file {path}: " + ("only in b" if path not in da else
                                                        "only in a" if path not in db else "content differs"))
        out += [line if line.startswith("  ") else line + " (built by the code under test)"
                for line in tablediff(fixture, ba, bb, examples)]
    return out


def selftest() -> None:
    def case(row, fixture="maya", complaint=False, structured=None, ms=1000):
        return {"bank": "must", "row": row, "fixture": fixture, "screen": "Bot", "question": "q",
                "outcome": "answered", "structured": structured or [], "complaint": complaint, "ms": ms}

    ok = {"facts": "PASS", "false": False, "readable": True, "why": "ok"}
    key = {"1": case("1"), "2": case("1", "longrun"), "3": case("2", complaint=True), "4": case("2", "longrun", True)}
    v = case_verdicts(key, {n: ok for n in key}, {n: ok for n in key}, {})
    assert all(x["verdict"] == "PASS" for x in v.values())
    assert score(v, ["1", "2"], {}, [])[-1].startswith("PASS"), score(v, ["1", "2"], {}, [])
    # A row asked nowhere, or never on the long-running fixture.
    assert "rows not asked: 3" in score(v, ["1", "2", "3"], {}, [])[-1]
    # A complaint row's miss blocks; a waiver needs its told date.
    miss = {**ok, "facts": "FAIL"}
    v = case_verdicts(key, {**{n: ok for n in key}, "4": miss}, {**{n: ok for n in key}, "4": miss}, {})
    assert "complaint rows failed: 2" in score(v, ["1", "2"], {}, [])[-1]
    assert "without a row, a reason" in score(v, ["1", "2"], {}, [{"row": "2", "reason": "model"}])[-1]
    waived = score(v, ["1", "2"], {}, [{"row": "2", "reason": "model", "told": "2026-12-18"}])[-1]
    assert waived.startswith("PASS") and "row 2 waived" in waived, waived
    # A split unsettled fails; settled, it stands.
    v = case_verdicts(key, {**{n: ok for n in key}, "1": miss}, {n: ok for n in key}, {})
    assert v["1"]["facts"] == "UNSURE" and v["1"]["verdict"] == "FAIL"
    v = case_verdicts(key, {**{n: ok for n in key}, "1": miss}, {n: ok for n in key}, {"1": ok})
    assert v["1"]["verdict"] == "PASS"
    # Either scorer's false stands; code's floor fails whatever they say.
    v = case_verdicts(key, {**{n: ok for n in key}, "1": {**ok, "false": True}}, {n: ok for n in key}, {})
    assert "false claims on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    k2 = {**key, "1": case("1", structured=["says it has no memory, while it holds 40"])}
    v = case_verdicts(k2, {n: ok for n in k2}, {n: ok for n in k2}, {})
    assert "no memory while it holds some, on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    k3 = {**key, "1": case("1", structured=["hard to read: a sentence of 70 words"])}
    v = case_verdicts(k3, {n: ok for n in k3}, {n: ok for n in k3}, {})
    assert v["1"]["verdict"] == "FAIL" and "hard to read 1 rows" in score(v, ["1", "2"], {}, [])[0]
    k4 = {**key, "1": case("1", ms=61_000)}
    v = case_verdicts(k4, {n: ok for n in k4}, {n: ok for n in k4}, {})
    assert "over 60 s on rows 1" in score(v, ["1", "2"], {}, [])[-1]
    # Not fewer rows than an old baseline (no rule: "not_fewer" named).
    v = case_verdicts(key, {**{n: ok for n in key}, "2": miss}, {**{n: ok for n in key}, "2": miss}, {})
    old = {"version": "0.5.10", "passed": 2, "rows_must": "not_fewer"}
    assert "fewer than 0.5.10's 2" in score(v, ["1", "2"], old, [])[-1]
    # D-201: the floor and the complaint rule come from the baseline file.
    floor = {"version": "0.5.45", **FLOOR_RULE, "passed": 1, "of": 2, "complaint": {"2": "FAIL"}}
    every = {n: ok for n in key}
    # Below (or at) the floor fails, whatever else passes.
    v = case_verdicts(key, {**every, "2": miss}, {**every, "2": miss}, {})
    at = score(v, ["1", "2"], floor, [])[-1]
    assert at.startswith("FAIL") and "1 rows pass, not more than 0.5.45's 1" in at, at
    # Above the floor but a complaint row missed fails.
    k5 = {**key, "5": case("3"), "6": case("3", "longrun")}
    v = case_verdicts(k5, {**{n: ok for n in k5}, "4": miss}, {**{n: ok for n in k5}, "4": miss}, {})
    above = score(v, ["1", "2", "3"], floor, [])[-1]
    assert above.startswith("FAIL") and "complaint rows failed: 2" in above and "rows pass, not more" not in above, above
    # Above the floor with every complaint row passing passes.
    v = case_verdicts(k5, {n: ok for n in k5}, {n: ok for n in k5}, {})
    clear = score(v, ["1", "2", "3"], floor, [])[-1]
    assert clear.startswith("PASS") and "more than 0.5.45's 1" in clear, clear
    # A complaint row the baseline passed may never fail, even under "kept".
    kept_rule = {**floor, "complaint_must": "kept", "complaint": {"2": "PASS"}}
    v = case_verdicts(k5, {**{n: ok for n in k5}, "4": miss}, {**{n: ok for n in k5}, "4": miss}, {})
    assert "complaint rows that passed in 0.5.45 fail: 2" in score(v, ["1", "2", "3"], kept_rule, [])[-1]
    # A baseline file without a rule holds the strictest: more rows, every complaint row.
    v = case_verdicts(key, {**every, "2": miss}, {**every, "2": miss}, {})
    assert "not more than 0.5.45's 1" in score(v, ["1", "2"], {"version": "0.5.45", "passed": 1}, [])[-1]
    # The rows to score skip report rows and take V rows.
    must = "| # | Q |\n|---|---|\n| 1 | a | M · Bot | x | y |\n| 56 | (no question) | R | x | y |\n"
    assert rows_to_score(must, "| V1 | q | M · Bot | x | y |\n") == ["1", "V1"]
    # The seal: verify reads a hand line after the machine's as not its own.
    import tempfile
    global EVIDENCE, BASELINE
    keep = (EVIDENCE, BASELINE)
    with tempfile.TemporaryDirectory() as tmp:
        EVIDENCE = pathlib.Path(tmp)
        BASELINE = EVIDENCE / "baseline.json"
        cases_path, folder, report, _ = paths("9.9.9")
        folder.mkdir()
        (folder / "key.json").write_text(json.dumps(key))
        for f in ("run-a.json", "run-b.json"):
            (folder / f).write_text(json.dumps({n: ok for n in key}))
        report.write_text("bank 9.9.9\ncommit abc\nSCORING PENDING\n")
        wanted = rows_to_score(MUST_PASS.read_text(encoding="utf-8"), MEMORY_ROWS.read_text(encoding="utf-8"))
        merge("9.9.9")
        assert "rows not asked" in (verify("9.9.9") or ""), verify("9.9.9")
        report.write_text(report.read_text() + "PASS (D-200: by hand)\n")
        assert "machine's verdict" in (verify("9.9.9") or "")
        assert wanted and "56" not in wanted and "V7" in wanted
    EVIDENCE, BASELINE = keep
    sheet_selftest()
    data_selftest()
    print("bot-gate selftest: OK")


def sheet_selftest() -> None:
    """The scorers' sheet: the checklists' parsing, and the sheet itself:
    the truth inlined, each case's own fixture's part, and no automated
    match on it."""
    import tempfile
    # Parsing: stacked headers share a body; "all" comes first; checks leave the shown text.
    lists = parse_checklists(
        "# t\n\n## 4 · devon\n## 8 · devon\n\n- must: 5 in all. {num 5}\n- extra: Release 3.2. {name Release 3.2}\n"
        "- false: tasks given.\n- kind: short\n\n## 4 · all\n\n- must: Pools, not tasks.\n- not false: a partial list.\n"
        "\n## Notes\n- must: ignored\n")
    assert set(lists) == {("4", "devon"), ("8", "devon"), ("4", "all")}, lists
    cl = checklist_for(lists, "4", "devon")
    assert [i["text"] for i in cl["items"]] == ["Pools, not tasks.", "5 in all.", "Release 3.2."], cl
    assert cl["items"][1]["checks"] == [("num", ["5"])] and cl["kind"] == "short" and cl["false"] == ["tasks given."]
    assert checklist_for(lists, "8", "devon")["items"][0]["text"] == "5 in all."
    assert checklist_for(lists, "9", "devon") is None and checklist_for(lists, "4", "sam")["items"][0]["required"]
    # The sheet: checklist, the truth, the false and readable rules; --out leaves the run alone.
    global EVIDENCE, CHECKLISTS
    keep = (EVIDENCE, CHECKLISTS)
    with tempfile.TemporaryDirectory() as tmp:
        EVIDENCE, CHECKLISTS = pathlib.Path(tmp), pathlib.Path(tmp) / "checklists.md"
        CHECKLISTS.write_text("## 66 · maya\n\n- must: Three a day: 9:00 AM, 1:00 PM, 6:00 PM. {time 9:00} {time 13:00} "
                              "{time 18:00}\n- extra: Quiet hours.\n- false: Every hour.\n- not false: Weekends.\n"
                              "\n## 66 · longrun\n\n- means: Three a day here, 8:30 AM first.\n- must: 8:30 AM.\n"
                              "- false: 9:00 AM given.\n")
        cases_path, folder, _, _ = paths("9.9.8")
        doc = pathlib.Path(tmp) / "maya.md"
        doc.write_text("# Maya\n\n## Persona\n\nShe asks.\n\n## Data setup (fixture spec)\n\n| Accounts | Work Max |\n"
                       "\n### Clock\n\n1:05 PM.\n\n## Single questions\n\n| M1 | Facts: none |\n")
        rows = [{"run_facts": {"cases": 2}}, {"fixture_truth": "maya", "file": str(doc), "now": "Tue 1:05 PM"},
                {"bank": "must", "row": "66", "fixture": "maya", "screen": "Bot", "question": "How often?",
                 "must": "Three a day. **Sam:** no reports yet. **Maya:** 9, 1 and 6.", "fails_if": "interval",
                 "reply": "Three a day, at 9:00 AM, 1:00 and 6:00 PM.",
                 "rows": "", "structured": [], "complaint": True, "ms": 9},
                {"fixture_truth": "longrun", "truth": "# Fixture L\n\n- Reports at 8:30 AM.", "now": "Wed 2:30 PM"},
                {"bank": "must", "row": "66", "fixture": "longrun", "screen": "Bot", "question": "How often?",
                 "must": "Maya's own: SECRET-MAYA-TIMES", "fails_if": "SECRET-MAYA-FAILS", "reply": "At 8:30 AM.",
                 "rows": "", "structured": [], "complaint": True, "ms": 9},
                {"bank": "must", "row": "1", "fixture": "maya", "screen": "Bot", "question": "Whats in your memory?",
                 "must": "items", "fails_if": "-", "reply": "You told me 3 things; I noticed 1; see Memory",
                 "rows": "", "structured": [], "complaint": True, "ms": 9}]
        cases_path.write_text("\n".join(json.dumps(r) for r in rows) + "\n")
        out = blind("9.9.8", pathlib.Path(tmp) / "sheet.md")
        assert out.exists() and not folder.exists(), "--out writes the sheet only"
        sheet = blind("9.9.8").read_text()
        assert sheet == out.read_text() and (folder / "key.json").exists()
        for want in ('"items": {"1": true', "readable_fails", "## The false rule", "## The readable rule",
                     "pinned clock", "1. (required) Three a day: 9:00 AM, 1:00 PM, 6:00 PM.",
                     "2. (extra) Quiet hours.", "**False on this fixture**", "- Every hour.",
                     "**Not false here:**", "**Checklist:** none yet", "Passes: \"There are 5 pools",
                     "**Must say:** Three a day. **Maya:** 9, 1 and 6.", "| Accounts | Work Max |", "### Clock",
                     "**On this fixture the row means:** Three a day here, 8:30 AM first.", "- Reports at 8:30 AM."):
            assert want in sheet, want
        # No automated match, no other fixture's part, nothing but the data setup of the doc.
        for never in (": found", ": can't tell", "R3 words", "{time", "code:", "no reports yet", "She asks",
                      "Facts: none", "Read `", "SECRET-MAYA"):
            assert never not in sheet, never
        # merge still reads a run whose scorers wrote the new fields.
        ok = {"facts": "PASS", "false": False, "readable": True, "items": {"1": True}, "false_claims": [],
              "readable_fails": [], "why": "ok"}
        for f in ("run-a.json", "run-b.json"):
            (folder / f).write_text(json.dumps({"1": ok, "2": ok, "3": ok}))
        verdicts = case_verdicts(load(folder / "key.json"), load(folder / "run-a.json"), load(folder / "run-b.json"), {})
        assert all(v["verdict"] == "PASS" for v in verdicts.values())
    EVIDENCE, CHECKLISTS = keep
    # Parts per fixture, and every fixture's own truth in the repository.
    assert for_fixture("All. **Rosa:** r. **Sam:** s (0.5.9).", "sam") == "All. **Sam:** s (0.5.9)."
    assert for_fixture("**Rosa:** r. **Maya:** m.", "devon") == "-"
    assert for_fixture("**tf-cleanup:** stuck.", "maya") == "**tf-cleanup:** stuck."
    for fixture in ("maya", "devon", "priya", "rosa", "sam"):
        assert "|" in truth_text(f"docs/qa/bot-personas/{fixture}.md", fixture), fixture
    shared = "docs/qa/evidence/AJ-E3829/truth.md"
    assert "Fixture B" in truth_text(shared, "gate") and "Memory v2" not in truth_text(shared, "gate")
    assert truth_text(shared, "maintainer").startswith("## Memory v2")
    # The repo's own checklists parse, name only rows the gate scores, and check only literal facts.
    real = parse_checklists(CHECKLISTS.read_text(encoding="utf-8"))
    wanted = set(rows_to_score(MUST_PASS.read_text(encoding="utf-8"), MEMORY_ROWS.read_text(encoding="utf-8")))
    assert real and {row for row, _ in real} <= wanted, {row for row, _ in real} - wanted
    for (row, fixture), entry in real.items():
        assert entry["items"] or entry["means"] or entry["false"], (row, fixture)
        assert fixture in ("all", "maya", "devon", "priya", "rosa", "sam", "gate", "maintainer", "longrun", "install", "install_old"), fixture
        for item in entry["items"]:
            assert "{" not in item["text"] and item["text"], (row, fixture, item)
            for op, args in item["checks"]:
                if op == "time":
                    assert all(re.fullmatch(r"\d{1,2}:\d{2}", a) for a in args), (row, fixture, args)


def data_selftest() -> None:
    """The data comparison: same data passes, any difference refuses and is named."""
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        t = pathlib.Path(tmp)
        told = {"id": "m1", "authority": "user", "kind": "note", "source_id": "persona-fixture",
                "text": "web is my main project"}
        noticed = {"id": "m2", "authority": "app", "kind": "observed", "source_id": None, "payload": "a"}
        base = {"sam": {"now": "n", "files": {}, "varies": [], "tables": {
            "accounts": [{"id": 1}],
            "memory_records": [told, noticed],
            "gyrus_nodes": [{"id": 1, "key": "memory:m1", "authority": "user", "kind": "memory"},
                            {"id": 2, "key": "memory:m2", "authority": "app", "kind": "memory"}],
            "gyrus_links": [{"id": 1, "src": 1, "dst": 2, "kind": "about"}],
            "ai_log": [{"seq": 1, "stream": "usage", "verb": "read", "actor": "app"},
                       {"seq": 2, "stream": "memory", "verb": "linked", "actor": "app", "payload": "{}"}],
            "app_settings": [{"key": "bot.engine", "value": "apple"},
                             {"key": "learning.events_split", "value": "about,act"}]}}}

        def changed(edit) -> dict:
            dump = json.loads(json.dumps(base))
            edit(dump["sam"]["tables"])
            return dump

        def other_built(tb: dict) -> None:
            tb["memory_records"][1]["payload"] = "b"
            tb["gyrus_nodes"].insert(0, {"id": 9, "key": "event:x", "authority": "app", "kind": "event",
                                         "props": '{"event": "action_observed"}'})
            tb["ai_log"][1]["payload"] = '{"links": 2}'
            tb["app_settings"][1]["value"] = "about"

        dumps = {
            "a": base,
            "built": changed(other_built),
            "told": changed(lambda tb: tb["memory_records"][0].update(text="api is my main project")),
            "setting": changed(lambda tb: tb["app_settings"][0].update(value="local")),
            "user_node": changed(lambda tb: tb["gyrus_nodes"][0].update(label="x")),
            "log": changed(lambda tb: tb["ai_log"][0].update(verb="wrote")),
        }
        paths = {}
        for name, dump in dumps.items():
            paths[name] = t / f"{name}.json"
            paths[name].write_text(json.dumps(dump))
            (t / f"{name}.txt").write_text("bot-gate 9.9.9\n" + "\n".join(dump_lines(dump)) + "\n")
        seeded, built = split(base["sam"])
        assert [r["id"] for r in seeded["tables"]["memory_records"]] == ["m1"], seeded
        assert [r["id"] for r in built["memory_records"]] == ["m2"] and len(built["gyrus_links"]) == 1, built
        # Built rows that differ (with a node that moves the others' row
        # ids) pass, and are listed under "built by the code under test".
        why, said = compare(t / "a.txt", t / "built.txt", (paths["a"], paths["built"]))
        assert why is None, why
        assert said[0].startswith("built by the code under test"), said
        for table in ("memory_records", "gyrus_nodes", "ai_log", "app_settings"):
            assert any(f"sam.{table}:" in line for line in said), (table, said)
        assert compare(paths["a"], paths["built"])[0] is None
        # One told note changed on one head's dump refuses; so does any
        # other seeded row, whatever its table.
        for name in ("told", "setting", "user_node", "log"):
            why = compare(t / "a.txt", t / f"{name}.txt")[0]
            assert why and "differs on sam" in why, (name, why)
        assert compare(t / "a.txt", t / "a.txt") == (None, [])
        (t / "d.txt").write_text("bot-gate 0.5.212\nSCORING PENDING\n")
        assert "names no fixture data" in compare(t / "a.txt", t / "d.txt")[0]
    x = {"sam": {"now": "n", "tables": {"accounts": [{"id": 1}], "pools": []}, "files": {"f": "1"}}}
    y = {"sam": {"now": "n", "tables": {"accounts": [{"id": 1}, {"id": 2}], "pools": []}, "files": {"f": "2"}}}
    assert datadiff(x, x) == []
    said = datadiff(x, y)
    assert said[0] == "sam.accounts: 0 rows only in a, 1 only in b" and said[1] == '  b: {"id": 2}', said
    assert said[-1] == "sam file f: content differs", said
    total, lines = freeze()
    assert len(lines) == len(FROZEN) and re.fullmatch(r"[0-9a-f]{64}", total), "every frozen file is there"


def main(argv: list[str]) -> None:
    if argv[1:] == ["selftest"]:
        return selftest()
    if argv[1:] == ["freeze"]:
        total, lines = freeze()
        print("\n".join(lines) + f"\nfreeze sha256 {total}")
        return None
    if len(argv) in (4, 6) and argv[1] == "compare":
        paths = [pathlib.Path(p) for p in argv[2:]]
        why, said = compare(paths[0], paths[1], tuple(paths[2:]) or None)
        print(f"bot-gate compare: {why or 'OK (the same seeded data on every fixture)'}")
        if said:
            print("\n".join(said))
        sys.exit(1 if why else 0)
    if len(argv) == 3 and argv[1] == "datalines":
        print("\n".join(dump_lines(json.loads(pathlib.Path(argv[2]).read_text(encoding="utf-8")))))
        return None
    if len(argv) == 4 and argv[1] == "datadiff":
        said = datadiff(*(json.loads(pathlib.Path(p).read_text(encoding="utf-8")) for p in argv[2:]))
        print("\n".join(said) or "the same data")
        sys.exit(1 if said else 0)
    out = None
    if len(argv) == 5 and argv[1] == "blind" and argv[3] == "--out":
        out, argv = pathlib.Path(argv[4]).resolve(), argv[:3]
    if len(argv) != 3 or argv[1] not in ("blind", "merge", "verify", "baseline"):
        sys.exit(__doc__)
    command, version = argv[1], argv[2]
    if command == "blind":
        print(blind(version, out))
    elif command == "merge":
        print(merge(version))
    elif command == "baseline":
        print(keep_baseline(version))
    else:
        why = verify(version)
        print(f"bot-gate verify {version}: {why or 'OK (the machine verdict passes)'}")
        sys.exit(1 if why else 0)


if __name__ == "__main__":
    main(sys.argv)
