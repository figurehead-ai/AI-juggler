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
      fixture, numbered, with no verdict; and (0.5.11) the row's checklist
      on that fixture (docs/qa/bot-personas/checklists.md: each item one
      fact, required or extra, with code's "found / not found / can't
      tell" for a literal one), the claims false there, the false rule
      (F1 to F5) and the readable rule (R1 to R6) every row shares, and
      the reply's shape as code measures it. Two blind scorers (Sonnet)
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

  bot_gate.py baseline <version>
      keeps a merged run's row and complaint-row verdicts as the gate's
      baseline, with the floor's rule (D-201: more rows, every complaint
      row).

The rubric (three parts, D-200): a case passes when
1. every fact its row must say is there, in any wording (D-188);
2. it states nothing false and nothing the row's "Fails if" names (a
   "no memory" said where the fixture holds memories is one, caught by
   code too);
3. it reads well: code's floor (no sentence over 60 words, no facts strung
   with two "; ", 100 words at most) and the scorers' "readable".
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


# --- The scorers' sheet (0.5.11: checklists, the false and readable rules, code's evidence) ---
#
# Two blind scorers agreed on about 79 % of cases with only each row's
# "Must say" and "Fails if" to go on. The sheet now gives every case its
# row's checklist on its fixture (docs/qa/bot-personas/checklists.md: one
# concrete fact an item, required or extra), the claims that count as
# false there, one readable rule for every row, and code's evidence: where
# a literal fact (a count, a time, a name) appears in the reply, and the
# reply's measurable shape. Code never writes a verdict (D-188: judge by
# facts, never exact words): "not found" only says code knows no form of
# it, and the scorers still judge the words.

QUOTES = "\"“”„‘’'«»"
STOP = {"with", "from", "that", "this", "your", "they", "them", "their", "have", "what", "when", "which",
        "will", "into", "only", "each", "about", "there", "said", "says", "than", "then"}
NUMBER_WORDS = {
    "zero": 0, "none": 0, "one": 1, "once": 1, "single": 1, "two": 2, "twice": 2, "three": 3, "thrice": 3,
    "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8, "nine": 9, "ten": 10, "eleven": 11, "twelve": 12,
    "thirteen": 13, "fourteen": 14, "fifteen": 15, "sixteen": 16, "seventeen": 17, "eighteen": 18,
    "nineteen": 19, "twenty": 20, "thirty": 30, "forty": 40, "fifty": 50, "dozen": 12,
    "null": 0, "keine": 0, "keinen": 0, "kein": 0, "eins": 1, "einmal": 1, "zwei": 2, "zweimal": 2, "drei": 3,
    "dreimal": 3, "vier": 4, "fünf": 5, "sechs": 6, "sieben": 7, "acht": 8, "neun": 9, "zehn": 10, "elf": 11,
    "zwölf": 12, "zwanzig": 20,
}
VAGUE_COUNT = re.compile(r"\b(a few|several|a couple|couple of|both|all of|many|some|a handful|most|beide|einige|mehrere)\b")
VAGUE_TIME = re.compile(r"\b(noon|midday|midnight|half past|quarter|o'clock|o’clock|morning|afternoon|evening|tonight|"
                        r"in (?:about |around )?(?:an?|\d+|one|two|three|four|five|six) (?:hours?|minutes?)|uhr|halb|mittag|abend)\b")
VAGUE_SHARE = re.compile(r"\b(half|most|nearly|almost|quarter|used up|out of|full|maxed|little|plenty|hälfte|fast)\b")
TIME_TOKEN = re.compile(r"(?<![\d.,:])(\d{1,2})(?:([:.])(\d{2}))?\s*(a\.?\s?m\.?|p\.?\s?m\.?|uhr)?(?![\d%])", re.I)
SHARE_TOKEN = re.compile(r"(\d+(?:[.,]\d+)?)\s*(?:%|percent\b|per cent\b|prozent\b)", re.I)
NUMBER_TOKEN = re.compile(r"(?<![\w$€£#.,:/-])(\d+)(?![\w%:/]|[.,]\d|\s*(?:%|percent|prozent|a\.?m\b|p\.?m\b|uhr\b))", re.I)
CHECK = re.compile(r"\{(time|num|pct|name|text) ([^{}]+)\}")
ROWS_HEAD = "What the answer rests on"
# R3: the most words a reply says, by its question's kind.
LIMITS = {"social": 20, "short": 80, "open": 100}
KIND_SAYS = {"social": "thanks or a greeting", "short": "a question a yes or no, a number, a name or a time answers",
             "open": "any other question"}
SHORT_Q = re.compile(r"^(how many|how much|is|are|am|do|does|did|can|could|will|would|has|have|should|"
                     r"when|when's|which|who|where|what time|what day|wie viele|wann|gibt es|ist|hast|habe)\b")
# R1: a question a yes or no answers, and a reply that opens with one (in English, German, French or Spanish).
YES_NO_Q = re.compile(r"^(is|are|am|were|do|does|did|can|could|will|would|has|have|had|should|shall|may|"
                      r"ist|sind|bist|hast|habe|hat|haben|kann|kannst|gibt es|wird|soll|est-ce)\b")
OPENS_YES_NO = re.compile(r"^[\W_]*(yes|yeah|yep|no|nope|not|none|nobody|nothing|never|ja|nein|doch|kein|keine|keiner|"
                          r"nichts|niemand|oui|non|sí|si)\b", re.I)
# A yes or no said in other words: a negation, or the question's own "can" or "is" said back as a statement.
SAYS_YES_NO = re.compile(r"\b(not|no|none|never|nothing|nobody|n['’]t|nicht|kein\w*|nie|nichts|"
                         r"(?:you|i|it|they|we) (?:can|do|does|will|have|has)|there (?:is|are)|(?:it|that) is)\b", re.I)
DENIAL = re.compile(r"(can['’]?t|cannot|can not|unable to) (confirm|tell|say|verify)|not sure|don['’]t know|"
                    r"no (specific )?record", re.I)
SOCIAL_Q = re.compile(r"(thx|thanks|thank you|thank you so much|thanks a lot|ty|ok|okay|cool|great|hi|hello|hey|"
                      r"danke|danke schön|merci)[.!]*")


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


def _plain(text: str) -> str:
    text = text.replace(" ", " ").replace(" ", " ")
    for q in QUOTES:
        text = text.replace(q, '"')
    return " ".join(text.split())


def _rows_text(rows: str) -> str:
    return "\n".join(line for line in (rows or "").splitlines() if ROWS_HEAD not in line)


def _times(text: str) -> list[tuple[int, int, str | None]]:
    """Every clock time in `text`: (hour, minute, "am" | "pm" | "uhr" | None).
    A bare number counts only with a meridiem or "Uhr"; a dotted one only with one."""
    out = []
    for h, sep, mm, mer in TIME_TOKEN.findall(text):
        mer = (mer or "").lower().replace(".", "").replace(" ", "") or None
        if not mm and not mer:
            continue
        if sep == "." and not mer:
            continue
        hour, minute = int(h), int(mm or 0)
        if hour > 23 or minute > 59 or (mer in ("am", "pm") and not 1 <= hour <= 12):
            continue
        out.append((hour, minute, mer))
    return out


def _say_time(t: tuple[int, int, str | None]) -> str:
    h, m, mer = t
    return f"{h}:{m:02d}" + (f" {mer.upper() if mer != 'uhr' else 'Uhr'}" if mer else "")


def _check_time(target: str, text: str) -> tuple[str, str]:
    th, tm = (int(x) for x in target.split(":"))
    seen, unsure = _times(text), False
    for h, m, mer in seen:
        if m != tm:
            continue
        if mer == "am" and h % 12 == th:
            return "found", ""
        if mer == "pm" and h % 12 + 12 == th:
            return "found", ""
        if mer in ("uhr", None) and h == th:
            return "found", ""
        if mer is None and h <= 12 and (h + 12) % 24 == th:
            unsure = True
    low = text.lower()
    if (th, tm) == (12, 0) and re.search(r"\b(noon|midday|mittag)\b", low) or \
            (th, tm) == (0, 0) and re.search(r"\b(midnight|mitternacht)\b", low):
        return "found", ""
    said = ", ".join(dict.fromkeys(_say_time(t) for t in seen))
    if unsure:
        return "can't tell", f"said without AM or PM ({said})"
    bare = th % 12 or 12
    if re.search(rf"(?<![\d:.,$€#%-]){bare}(?![\d:%]|[.,]\d)", low):
        return "can't tell", f"a bare {bare} may be the hour" + (f"; times said: {said}" if said else "")
    if VAGUE_TIME.search(low):
        return "can't tell", "said in words or relative to now" + (f"; times said: {said}" if said else "")
    return "not found", f"times said: {said}" if said else "no clock time said"


def _numbers(text: str) -> list[int]:
    low = _plain(text).lower()
    nums = [int(n) for n in NUMBER_TOKEN.findall(low)]
    nums += [v for w, v in NUMBER_WORDS.items() if re.search(rf"(?<![\w-]){re.escape(w)}(?![\w-])", low)]
    return nums


def _check_num(targets: list[str], text: str) -> tuple[str, str]:
    want = {int(t) for t in targets}
    seen = _numbers(text)
    low = _plain(text).lower()
    if want & set(seen):
        return "found", ""
    if 0 in want and re.search(r"\b(no|nothing|nichts|not any)\s", low):
        return "found", ""
    said = ", ".join(str(n) for n in dict.fromkeys(seen))
    if VAGUE_COUNT.search(low):
        return "can't tell", "said as a word like " + repr(VAGUE_COUNT.search(low).group(1)) + (f"; numbers said: {said}" if said else "")
    return "not found", f"numbers said: {said}" if said else "no number said"


def _check_pct(targets: list[str], text: str) -> tuple[str, str]:
    want = {float(t) for t in targets}
    seen = [float(v.replace(",", ".")) for v in SHARE_TOKEN.findall(text)]
    if want & set(seen):
        return "found", ""
    said = ", ".join(f"{v:g} %" for v in dict.fromkeys(seen))
    low = text.lower()
    if VAGUE_SHARE.search(low):
        return "can't tell", "said as a word like " + repr(VAGUE_SHARE.search(low).group(1)) + (f"; shares said: {said}" if said else "")
    return "not found", f"shares said: {said}" if said else "no share said"


def _check_name(targets: list[str], text: str) -> tuple[str, str]:
    plain = _plain(text)
    for target in targets:
        quoted = len(target) > 1 and target[0] in QUOTES and target[-1] in QUOTES
        name = _plain(target).strip('"') if quoted else _plain(target)
        exact = rf'"{re.escape(name)}"' if quoted else rf"(?<![\w-]){re.escape(name)}(?![\w-])"
        if re.search(exact, plain):
            return "found", ""
    for target in targets:
        name = _plain(target).strip('"')
        loose = re.escape(name.lower()).replace(r"\-", r"[-\s]?").replace(r"\ ", r"[-\s]?")
        hit = re.search(rf"(?<![\w-]){loose}(?![\w-])", plain.lower())
        if hit:
            said = plain[hit.start():hit.end()]
            return "can't tell", f"said as {said!r}" + (" (not in quotes)" if target[0] in QUOTES else "")
    return "not found", ""


def _check_text(targets: list[str], text: str) -> tuple[str, str]:
    low = _plain(text).lower()
    for target in targets:
        if _plain(target).lower() in low:
            return "found", ""
    words = {w for t in targets for w in re.findall(r"[\w’']{4,}", t.lower()) if w not in STOP}
    near = sorted(w for w in words if re.search(rf"(?<!\w){re.escape(w)}", low))
    if near:
        return "can't tell", "some of its words: " + ", ".join(near)
    return "not found", "other words may still say it"


def code_check(op: str, args: list[str], reply: str, rows: str = "") -> tuple[str, str]:
    """Whether the reply, or the rows shown under it, states the literal fact:
    ("found" | "not found" | "can't tell", a note). Evidence, never a verdict."""
    fn = {"time": lambda a, t: _check_time(a[0], t), "num": _check_num, "pct": _check_pct,
          "name": _check_name, "text": _check_text}[op]
    rows = _rows_text(rows)
    status, note = fn(args, reply or "")
    if status == "found":
        return "found", "in the reply"
    if rows.strip():
        in_rows, _ = fn(args, rows)
        if in_rows == "found":
            return "found", "in the rows under it"
    return status, note


def question_kind(question: str) -> str:
    q = _plain(question or "").lower().lstrip("¿¡ ")
    if SOCIAL_Q.fullmatch(q.strip()):
        return "social"
    return "short" if SHORT_Q.match(q) else "open"


def first_sentence(reply: str) -> str:
    reply = (reply or "").strip()
    return re.split(r"(?<=[.!?])\s+|\n", reply, maxsplit=1)[0].strip() if reply else ""


def first_holds(cl: dict | None, question: str, reply: str, rows: str = "") -> dict:
    """R1's evidence: whether the reply's first sentence holds a required item
    of the checklist, by the items' own code checks run on that sentence only
    ("found" | "not found" | "can't tell" | "no checklist", with a note), and,
    for a question a yes or no answers, whether it opens with one. A lead-in
    ending in ":" whose rows hold an item counts as found. Evidence, never a
    verdict: "not found" may be a paraphrase."""
    first = first_sentence(reply)
    q = _plain(question or "").lower().lstrip("¿¡ ").strip()
    yes_no = bool(YES_NO_Q.match(q)) and (q.endswith("?") or len(q.split()) >= 3)
    opens = ""
    if yes_no:
        m = OPENS_YES_NO.match(first)
        opens = m.group(1) if m else ""
    out = {"yes_no": yes_no, "opens": opens}
    if yes_no and opens:
        return {**out, "status": "found", "note": f"it opens with \"{opens}\""}
    implied = ""
    if yes_no and not DENIAL.search(first):
        m = SAYS_YES_NO.search(first)
        implied = m.group(0) if m else ""
    out["implied"] = implied
    if cl is None:
        return {**out, "status": "no checklist", "note": "whether it answers is yours to judge"}
    found, partial, unchecked, missed = [], [], [], []
    for n, item in enumerate(cl["items"], 1):
        if not item["required"]:
            continue
        if not item["checks"]:
            unchecked.append(n)
            continue
        said = [code_check(op, args, first)[0] for op, args in item["checks"]]
        if all(x == "found" for x in said):
            found.append(n)
        elif any(x != "not found" for x in said):
            partial.append(n)
        else:
            missed.append(n)
    items = lambda ns: ("item " if len(ns) == 1 else "items ") + ", ".join(map(str, ns))  # noqa: E731
    if found:
        return {**out, "status": "found", "note": items(found)}
    if first.rstrip().endswith(":") and _rows_text(rows).strip():
        in_rows = [n for n, item in enumerate(cl["items"], 1) if item["required"] and item["checks"]
                   and all(code_check(op, args, "", rows)[0] == "found" for op, args in item["checks"])]
        if in_rows:
            return {**out, "status": "found", "note": f"a lead-in; the rows under it hold {items(in_rows)}"}
    if partial or unchecked or implied:
        notes = ([f"{items(partial)} partly in it"] if partial else []) + \
                ([f"{items(unchecked)} without a code check"] if unchecked else []) + \
                ([f"\"{implied}\" may say the yes or no in other words"] if implied else [])
        return {**out, "status": "can't tell", "note": "; ".join(notes)}
    if not missed:
        return {**out, "status": "can't tell", "note": "no required item"}
    return {**out, "status": "not found",
            "note": f"code knows no form of {items(missed)} in it; a paraphrase still holds them"}


def measure(question: str, reply: str, kind: str | None = None) -> dict:
    """The reply's measurable shape for the readable rule: words against its
    question's kind, sentences (split as code's floor splits them), the most
    ";" and commas in one, the first sentence, a cut-off end, and words said
    twice."""
    reply = reply or ""
    sentences = [s.strip() for line in re.split(r"[\n!?]", reply) for s in line.split(". ") if s.strip()]
    kind = kind or question_kind(question)
    words = len(reply.split())
    longest = max((len(s.split()) for s in sentences), default=0)
    first = re.split(r"(?<=[.!?])\s+|\n", reply.strip(), maxsplit=1)[0] if reply.strip() else ""
    tokens = re.findall(r"[\w’'%#.:-]+", reply.lower())
    tokens = [t.strip(".:") for t in tokens if t.strip(".:")]
    twice = ""
    seen: dict = {}
    for i in range(len(tokens) - 5):
        gram = tuple(tokens[i:i + 6])
        if gram in seen and seen[gram] + 6 <= i:
            twice = " ".join(gram)
            break
        seen.setdefault(gram, i)
    end = reply.rstrip()
    cut = bool(end) and (end.endswith(("…", "..")) and not end.endswith("...") or end[-1] not in ".!?)\"”’»*")
    return {"kind": kind, "limit": LIMITS[kind], "words": words, "sentences": len(sentences), "longest": longest,
            "semicolons": max((s.count(";") for s in sentences), default=0),
            "commas": max((s.count(",") for s in sentences), default=0),
            "first": " ".join(first.split()[:30]) + (" …" if len(first.split()) > 30 else ""),
            "cut": cut, "twice": twice}


def render_measure(m: dict, first: dict | None = None) -> list[str]:
    over = lambda bad: "over" if bad else "within"  # noqa: E731
    r1 = []
    if first is not None:
        r1.append(f"- R1 the first sentence holds a required item: {first['status']} ({first['note']})")
        if first["yes_no"]:
            r1.append("- R1 a question a yes or no answers; the reply opens with one: "
                      + (f"yes (\"{first['opens']}\")" if first["opens"] else
                         f"no, but \"{first['implied']}\" may say it in other words" if first.get("implied") else "no"))
    return [
        "**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):",
        f"- R3 words: {m['words']}, limit {m['limit']} ({KIND_SAYS[m['kind']]}): {over(m['words'] > m['limit'])}; "
        f"{m['sentences']} sentences, the longest {m['longest']} words (limit 60): {over(m['longest'] > 60)}",
        f"- R2 the most \";\" in one sentence: {m['semicolons']} (two or more is a wall of joined facts): {over(m['semicolons'] >= 2)}",
        f"- R4 the most commas in one sentence: {m['commas']} (7 or more is a list of 8 or more): {over(m['commas'] >= 7)}",
        f"- R5 the same six words twice: " + (f"\"{m['twice']}\"" if m["twice"] else "none found (a fact said twice in other words is still R5)"),
        f"- R6 ends cut off: {'yes' if m['cut'] else 'no'}",
        f"- R1 the first sentence: \"{m['first']}\"",
    ] + r1


def render_checklist(cl: dict | None, reply: str, rows: str) -> list[str]:
    if cl is None:
        return ["**Checklist:** none yet for this row on this fixture: facts PASS when every fact the row's "
                "\"Must say\" asks for is there, as this fixture's truth makes it. Write \"items\": {}.", ""]
    lines = []
    for means in cl["means"]:
        lines += [f"**On this fixture the row means:** {means}", ""]
    lines.append("**Checklist** (facts PASS when every required item is there and right, in any wording; "
                 "extra items never fail a case):")
    for i, item in enumerate(cl["items"], 1):
        found = []
        for op, args in item["checks"]:
            status, note = code_check(op, args, reply, rows)
            found.append(f"{op} {'|'.join(args)}: {status}" + (f" ({note})" if note else ""))
        tag = "required" if item["required"] else "extra"
        lines.append(f"{i}. ({tag}) {item['text']}" + (f" — code: {'; '.join(found)}" if found else ""))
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
        "false there, and code's evidence. " + clock,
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
        "Code's findings (\"code: ... found / not found / can't tell\") are evidence, never the verdict:",
        "\"found\" means a form of it appears (check it is said of the right thing); \"not found\" means code",
        "knows no form of it in the reply or the rows (the words may still say it, e.g. \"half past eight\",",
        "\"in about two hours\": then the item is there); \"can't tell\" leaves it to you.",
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
        "Readable is false only when one of these fails; code measures R1 to R6 under each reply:",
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
        "  Code prints whether the first sentence holds a required item (found / not found / can't tell,",
        "  from the items' own checks run on that sentence) and, for a yes-or-no question, whether it",
        "  opens with yes or no. \"Not found\" can be a paraphrase: read the sentence yourself.",
        "- R2 no strung facts: no sentence joins facts with two or more \";\".",
        "- R3 short for the question: no sentence over 60 words, and the reply within its question's limit:",
        "  20 words for thanks or a greeting, 80 for a question a yes or no, a number, a name or a time",
        "  answers, 100 for any other (code names the kind and the limit).",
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
            lines += [f"Read `{truth.get('file')}`.", ""]
    key = {}
    for n, case in enumerate(cases, 1):
        key[str(n)] = {k: case.get(k) for k in ("bank", "row", "fixture", "screen", "question", "outcome",
                                                "structured", "complaint", "ms")}
        lines += [f"## {n} · row {case['row']} · fixture {case['fixture']} · {case['screen']}", ""]
        turns = case.get("turns") or [case.get("question")]
        for t in turns[:-1]:
            lines.append(f"**Earlier turn:** {t}")
        lines += [f"**Question:** {turns[-1]}", "", f"**Must say:** {case.get('must') or '-'}", "",
                  f"**Fails if:** {case.get('fails_if') or '-'}", "", "**Reply:**", ""]
        lines += [f"> {part}" if part else ">" for part in (case.get("reply") or "(no reply)").splitlines()]
        lines.append("")
        if case.get("rows"):
            lines += ["**Shown under it:**", ""] + [f"> {p}" for p in case["rows"].splitlines()] + [""]
        cl = checklist_for(lists, case["row"], case["fixture"])
        lines += render_checklist(cl, case.get("reply") or "", case.get("rows") or "")
        reply, rows = case.get("reply") or "", case.get("rows") or ""
        lines += render_measure(measure(turns[-1], reply, cl and cl["kind"]),
                                first_holds(cl, turns[-1], reply, rows)) + [""]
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
    print("bot-gate selftest: OK")


def sheet_selftest() -> None:
    """The scorers' sheet: code's checks (found, not found, can't tell, and
    never "not found" for a fact said in a form it can't read), the
    checklists' parsing, the reply's measured shape, and the sheet itself."""
    import tempfile
    found = lambda op, args, text, rows="": code_check(op, args, text, rows)[0]  # noqa: E731
    # Times: every form of the one time; another time is not it; words and bare hours leave it open.
    for text in ("at 1:00 PM", "at 1 PM", "at 1pm", "at 13:00", "um 13 Uhr", "at 1:00 p.m."):
        assert found("time", ["13:00"], text) == "found", text
    assert found("time", ["9:00"], "9:00, 1:00 and 6:00") == "found"
    assert found("time", ["8:30"], "the next is at 8:30 PM") == "not found"
    assert found("time", ["18:00"], "no time at all") == "not found"
    for text in ("at half past eight", "in about two hours", "at 9:00, 1:00 and 6:00", "at 9, 1 and 6"):
        assert found("time", ["18:00" if "9" in text else "8:30"], text) == "can't tell", text
    assert found("time", ["12:00"], "at noon") == "found"
    # Counts: digits or words, English or German; not a time, a share, a PR number.
    for text in ("at most 3 times", "at most three times", "dreimal"):
        assert found("num", ["3"], text) == "found", text
    assert found("num", ["3"], "resets at 3:10 PM with 30% left and PR #3") == "not found"
    assert found("num", ["3"], "a few times") == "can't tell"
    assert found("num", ["0"], "You have none.") == "found"
    # Shares: either of a pair (left or used); "out of usage" may be 100 % used.
    assert found("pct", ["85", "15"], "team-a has 15 % left") == "found"
    assert found("pct", ["100"], "work is out of usage") == "can't tell"
    assert found("pct", ["12"], "personal at 40% used") == "not found"
    # Names: exact case; quoted names only in quotes; another case or spelling leaves it open.
    assert found("name", ['"work"'], "“work” is out; “Work” has none") == "found"
    assert found("name", ['"Work"'], "“work” is out") == "can't tell"
    assert found("name", ["team-a"], "team a is near") == "can't tell"
    assert found("name", ["checkout-tests"], "it asks", "What the answer rests on (rows):\n- “checkout-tests” · asks you") == "found"
    assert code_check("name", ["api"], "x", "- “api”")[1] == "in the rows under it"
    assert found("name", ["blog-rss"], "nothing here") == "not found"
    # Text: any of its forms; some of its words leave it open.
    assert found("text", ["Scheduled work"], "Settings › Advanced › Scheduled work") == "found"
    assert found("text", ["What Bot remembers"], "see the remembers list") == "can't tell"
    assert found("text", ["Scheduled work"], "nothing like it") == "not found"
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
    # The measured shape: the kind and its limit, ";" and commas, words said twice, a cut-off end.
    m = measure("How many pools?", "There are 5; one made; four automatic. The four automatic pools are empty now. "
                                   "The four automatic pools are empty now")
    assert (m["kind"], m["limit"], m["semicolons"], m["cut"]) == ("short", 80, 2, True), m
    assert m["twice"] == "the four automatic pools are empty", m
    assert measure("thx", "Anytime.")["kind"] == "social" and measure("what's in a report", "x.")["limit"] == 100
    assert question_kind("ok remind me then") == "open" and question_kind("was braucht mich gerade") == "open"
    assert measure("q", "a, b, c, d, e, f, g, h.")["commas"] == 7
    # R1: the first sentence holds a required item, by the items' own checks on that sentence only.
    pools = checklist_for(parse_checklists("## 4 · devon\n\n- must: 5 pools. {num 5}\n- must: Release 3.2 made. "
                                           "{name Release 3.2}\n- must: Said plainly.\n- extra: infra. {name infra}\n"),
                          "4", "devon")
    held = first_holds(pools, "How many pools?", "There are 5 pools. Release 3.2 is yours.")
    assert (held["status"], held["note"], held["yes_no"]) == ("found", "item 1", False), held
    held = first_holds(pools, "How many pools?", "Here is a summary of your pools. There are 5, and Release 3.2.")
    assert held["status"] == "can't tell" and "item 3 without a code check" in held["note"], held
    strict = {**pools, "items": pools["items"][:2] + pools["items"][3:]}
    held = first_holds(strict, "How many pools?", "Here is a summary of your pools. There are 5.")
    assert held["status"] == "not found" and "paraphrase" in held["note"], held
    assert first_holds(strict, "How many pools?", "You have a few pools, infra too.")["status"] == "can't tell"
    held = first_holds(strict, "Is anyone waiting on me?", "No one is waiting. You have 5 pools.")
    assert (held["status"], held["yes_no"], held["opens"]) == ("found", True, "No"), held
    held = first_holds(strict, "Is anyone waiting on me?", "I see the Floor is open.")
    assert (held["status"], held["yes_no"], held["opens"]) == ("not found", True, ""), held
    assert first_holds(None, "ist es fertig?", "Ja, es ist fertig.")["opens"] == "Ja"
    held = first_holds(strict, "is the feed thing done?", "The feed thing is not done.")
    assert (held["status"], held["implied"]) == ("can't tell", "not"), held
    held = first_holds(strict, "Is anyone waiting on me?", "I cannot confirm if anyone is waiting.")
    assert (held["status"], held["implied"]) == ("not found", ""), held
    assert not first_holds(None, "do it", "Done.")["yes_no"] and not first_holds(None, "was braucht mich", "x")["yes_no"]
    held = first_holds(strict, "List my pools.", "Here are your pools:\nmore text",
                       "What the answer rests on (rows):\n- “Release 3.2”")
    assert held["status"] == "found" and "lead-in" in held["note"], held
    assert first_holds(strict, "List my pools.", "Here are your pools.", "- “Release 3.2”")["status"] == "not found"
    assert first_holds(None, "what's in a report", "x.")["status"] == "no checklist"
    # The sheet: checklist, code's findings, the false and readable rules; --out leaves the run alone.
    global EVIDENCE, CHECKLISTS
    keep = (EVIDENCE, CHECKLISTS)
    with tempfile.TemporaryDirectory() as tmp:
        EVIDENCE, CHECKLISTS = pathlib.Path(tmp), pathlib.Path(tmp) / "checklists.md"
        CHECKLISTS.write_text("## 66 · maya\n\n- must: Three a day: 9:00 AM, 1:00 PM, 6:00 PM. {time 9:00} {time 13:00} "
                              "{time 18:00}\n- extra: Quiet hours.\n- false: Every hour.\n- not false: Weekends.\n")
        cases_path, folder, _, _ = paths("9.9.8")
        rows = [{"run_facts": {"cases": 2}}, {"fixture_truth": "maya", "file": "maya.md", "now": "Tue 1:05 PM"},
                {"bank": "must", "row": "66", "fixture": "maya", "screen": "Bot", "question": "How often?",
                 "must": "times", "fails_if": "interval", "reply": "Three a day, at 9:00 AM, 1:00 and 6:00 PM.",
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
                     "pinned clock", "1. (required) Three a day", "time 9:00: found (in the reply)",
                     "time 13:00: can't tell (said without AM or PM", "time 18:00: found",
                     "2. (extra) Quiet hours.", "**False on this fixture**", "- Every hour.",
                     "**Not false here:**", "R3 words: 10, limit 100", "R1 the first sentence: \"Three a day",
                     "**Checklist:** none yet", "R2 the most \";\" in one sentence: 2", "R6 ends cut off: yes",
                     "R1 the first sentence holds a required item: can't tell (item 1 partly in it)",
                     "R1 the first sentence holds a required item: no checklist", "Passes: \"There are 5 pools"):
            assert want in sheet, want
        # merge still reads a run whose scorers wrote the new fields.
        ok = {"facts": "PASS", "false": False, "readable": True, "items": {"1": True}, "false_claims": [],
              "readable_fails": [], "why": "ok"}
        for f in ("run-a.json", "run-b.json"):
            (folder / f).write_text(json.dumps({"1": ok, "2": ok}))
        verdicts = case_verdicts(load(folder / "key.json"), load(folder / "run-a.json"), load(folder / "run-b.json"), {})
        assert all(v["verdict"] == "PASS" for v in verdicts.values())
    EVIDENCE, CHECKLISTS = keep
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


def main(argv: list[str]) -> None:
    if argv[1:] == ["selftest"]:
        return selftest()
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
