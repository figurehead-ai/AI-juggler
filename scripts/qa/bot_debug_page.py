#!/usr/bin/env python3
"""One Bot turn from Bot debug log, as a readable page (0.5.11).

    scripts/qa/bot_debug_page.py <log> [--turn <id> | --last] [--html] [-o <file>]

<log> is the file Settings > Advanced > Bot debug log writes
(`logs/bot-debug.jsonl` in AI Juggler's data folder): JSON lines, one object
per step, each with its turn's id. The page shows the turn's head (build,
engine, model, window, question, screen, thread with ages, memories), the
smart context with why each line came in, every request in its sections
(with what the row cut or dropped, and the send-back it carried), the tools
called with their results, every draft, every check's verdict, the steps,
and what was finally shown and by which path, with timings.

Markdown by default; --html wraps the same page in a plain HTML file. With
no --turn the last turn is shown (--last says so explicitly). Standard
library only; reads only the file it is given.
"""

from __future__ import annotations

import argparse
import html
import json
import sys
from pathlib import Path


def read_turns(path: Path) -> dict[str, list[dict]]:
    """Every turn's lines, by id, in file order."""
    turns: dict[str, list[dict]] = {}
    with path.open(encoding="utf-8") as f:
        for n, raw in enumerate(f, 1):
            raw = raw.strip()
            if not raw:
                continue
            try:
                line = json.loads(raw)
            except json.JSONDecodeError:
                print(f"line {n}: not JSON, skipped", file=sys.stderr)
                continue
            turns.setdefault(line.get("turn", "?"), []).append(line)
    return turns


def fence(text: str, lang: str = "") -> str:
    """`text` in a code fence long enough for what it holds."""
    ticks = "```"
    while ticks in text:
        ticks += "`"
    return f"{ticks}{lang}\n{text.rstrip()}\n{ticks}\n"


def jdump(value) -> str:
    return json.dumps(value, ensure_ascii=False, indent=2)


def head_md(data: dict) -> list[str]:
    out = ["## Turn", ""]
    rows = [
        ("Question", data.get("question")),
        ("Asked (user's words)", data.get("asked")),
        ("Language", data.get("lang")),
        ("App version", data.get("app_version")),
        ("Prompt version", data.get("prompt_version")),
        ("Engine", f"{data.get('engine')} {data.get('engine_version') or ''}".strip()),
        ("Model", f"{data.get('model_name')} ({data.get('model_id')})"),
        ("Window (tokens)", data.get("window_tokens")),
        ("On this Mac", data.get("on_this_computer")),
        ("Setup step clicked", data.get("setup")),
    ]
    out += ["| | |", "|---|---|"]
    out += [f"| {k} | {str(v).replace('|', '/')} |" for k, v in rows if v is not None]
    out.append("")
    if data.get("screen"):
        out += ["**Screen asked from**", "", fence(jdump(data["screen"]), "json")]
    if data.get("here_lines"):
        out += ["**Screen lines**", ""] + [f"- {l}" for l in data["here_lines"]] + [""]
    thread = data.get("thread") or []
    out += ["**Conversation thread** (oldest first)", ""]
    if thread:
        for ex in thread:
            age = ex.get("age_s")
            ago = f"{age // 60} min ago" if isinstance(age, int) else "age unknown"
            out.append(f"- ({ago}) asked: {ex.get('asked')!r}; Bot said: {ex.get('said')!r}")
    else:
        out.append("- (none: the first question of this topic)")
    out.append("")
    if data.get("thread_records"):
        out += ["**Records talked about**", ""]
        out += [f"- {r.get('kind')} `{r.get('id')}`: {r.get('title')}" for r in data["thread_records"]]
        out.append("")
    if data.get("ledger"):
        out += ["**Earlier in the conversation (ledger)**", ""] + [f"- {l}" for l in data["ledger"]] + [""]
    out += [
        f"**Memories its words matched:** {', '.join(data.get('memories_matched') or []) or 'none'}",
        "",
        f"**Memories linked to the turn:** {', '.join(data.get('memories_linked') or []) or 'none'}",
        "",
    ]
    return out


def context_md(data: dict) -> list[str]:
    out = [f"## Smart context ({data.get('run')})", ""]
    out.append(
        f"Window {data.get('window_tokens')} tokens; step row {data.get('row_window')} in, "
        f"{data.get('row_output')} out; protocol {data.get('protocol')}; aside: {data.get('aside')}."
    )
    out.append("")
    seeded = data.get("seeded") or []
    out += ["### What brought the context in", ""]
    if seeded:
        for s in seeded:
            words = " / ".join(s.get("words") or [])
            handles = " ".join(s.get("handles") or [])
            out.append(f"- {s.get('by')}: {words}" + (f" [{handles}]" if handles else ""))
    else:
        out.append("- (no smart-context step: nothing seeded)")
    out.append("")
    lines = data.get("context") or []
    out += [f"### Context lines ({len(lines)})", ""]
    if lines:
        out += ["| # | Why it came in | Line |", "|---|---|---|"]
        for i, l in enumerate(lines, 1):
            why = (l.get("why") or "(see above)").replace("|", "/")
            line = l.get("line", "").replace("|", "/").replace("\n", " ")
            out.append(f"| {i} | {why} | {line} |")
    else:
        out.append("(none)")
    out.append("")
    for key, title in (("you", "User block"), ("now_facts", "Now facts"), ("card", "Capability card")):
        items = data.get(key) or []
        out += [f"### {title} ({len(items)})", ""] + ([f"- {x}" for x in items] or ["(none)"]) + [""]
    thread = data.get("thread") or {}
    for key in ("recent", "talked", "others"):
        items = thread.get(key) or []
        if items:
            out += [f"### Thread: {key}", ""] + [f"- {x}" for x in items] + [""]
    margins = data.get("meaning_margins") or []
    if margins:
        out += ["### Meaning margins (sections the question is near)", ""]
        out += ["| Section | Margin | Nearest clause |", "|---|---|---|"]
        for m in sorted(margins, key=lambda m: -float(m.get("margin") or 0)):
            out.append(f"| {m.get('section')} | {float(m.get('margin') or 0):.3f} | {m.get('clause')} |")
        out.append("")
    return out


def sections_md(data: dict, show_text: bool) -> list[str]:
    out = [f"### Request sections, step {data.get('step')} ({data.get('run')}), {data.get('tokens')} tokens", ""]
    cut = data.get("cut") or []
    dropped = data.get("dropped") or []
    if cut:
        out.append("Left out by the row: " + ", ".join(f"{c['section']}: {c['items_cut']} items cut" for c in cut if c.get("items_cut")))
    if dropped:
        out.append("Sections dropped whole: " + ", ".join(dropped))
    if not cut and not dropped:
        out.append("Nothing was cut or dropped.")
    out.append("")
    if data.get("send_back"):
        sb = data["send_back"]
        out += ["**Send-back note carried by this request**", "", fence(sb.get("sent") or sb.get("told") or "")]
    if show_text:
        for s in data.get("sections") or []:
            out += [f"<details><summary>{s.get('name')}</summary>", "", fence(s.get("text") or ""), "</details>", ""]
    return out


def request_md(data: dict) -> list[str]:
    req = data.get("request") or {}
    out = [f"### Request sent, step {data.get('step')} ({data.get('run')})", ""]
    out.append(f"Tools offered: {', '.join(data.get('offered') or []) or 'none'}; max tokens {req.get('max_tokens')}; decoding {req.get('decoding')}.")
    out.append("")
    out += ["<details><summary>Instructions (system prompt)</summary>", "", fence(req.get("instructions") or ""), "</details>", ""]
    out += ["<details><summary>Prompt</summary>", "", fence(req.get("prompt") or ""), "</details>", ""]
    return out


def draft_md(data: dict) -> list[str]:
    d = data.get("draft") or {}
    out = [f"### Draft ({data.get('model_name')}, {data.get('ms')} ms, {data.get('tokens_in')} in / {data.get('tokens_out')} out)", ""]
    if d.get("calls"):
        out += ["Native calls:", fence(jdump(d["calls"]), "json")]
    out += [fence(d.get("text") or "", "json")]
    return out


def tool_md(data: dict) -> list[str]:
    out = [f"### Tool `{data.get('tool')}` ({data.get('ms')} ms, {data.get('total')} records)", ""]
    out.append(f"Arguments: `{data.get('args')}`")
    if data.get("untrusted"):
        out.append("(read agent-written text)")
    out.append("")
    result = data.get("result") or []
    out += [fence("\n".join(result) if isinstance(result, list) else str(result))]
    return out


def check_md(data: dict) -> list[str]:
    verdict = data.get("verdict")
    line = f"### Check: **{verdict}**" + ("" if data.get("tone_checks", True) else " (tone checks off)")
    out = [line, ""]
    if data.get("reason"):
        out += [f"> {data['reason']}", ""]
    return out


def step_row(line: dict) -> str:
    s = (line.get("data") or {}).get("step") or {}
    run = (line.get("data") or {}).get("run")
    what = s.get("tool") or s.get("kind") or ""
    args = (s.get("args") or "").replace("|", "/")
    if len(args) > 120:
        args = args[:117] + "..."
    ln = s.get("line") or {}
    said = f"{ln.get('key', '')} {' / '.join(ln.get('args') or [])}".strip().replace("|", "/")
    return f"| {s.get('seq')} | {run} | {s.get('kind')} | {what} | {s.get('outcome')} | {s.get('ms')} | {args} | {said} |"


def final_md(data: dict) -> list[str]:
    out = ["## What was shown", ""]
    out += ["| | |", "|---|---|"]
    for k in ("path", "outcome", "shown_outcome", "model_name", "records_checked"):
        out.append(f"| {k} | {data.get(k)} |")
    used = data.get("used") or {}
    if used:
        out.append(f"| used | {', '.join(f'{k} {v}' for k, v in used.items())} |")
    out.append("")
    if data.get("shown_text"):
        out += [fence(data["shown_text"])]
    rows = data.get("shown_rows") or []
    if rows:
        out += ["Rows shown:", ""] + [f"- {r.get('kind')} `{r.get('id')}`: {r.get('title')}" for r in rows] + [""]
    return out


def page(turn_id: str, lines: list[dict], sections_text: bool) -> str:
    out = [f"# Bot turn `{turn_id}`", ""]
    total = max((l.get("t_ms") or 0) for l in lines)
    out.append(f"{len(lines)} steps recorded, {total} ms from the first to the last.")
    out.append("")
    steps = [l for l in lines if l.get("kind") == "step"]
    timeline = ["## Timeline", "", "| seq | kind | at (ms) | gap (ms) |", "|---|---|---|---|"]
    timeline += [f"| {l.get('seq')} | {l.get('kind')} | {l.get('t_ms')} | {l.get('gap_ms')} |" for l in lines]
    timeline.append("")
    body: list[str] = ["## Steps in order", ""]
    final: list[str] = []
    for line in lines:
        kind, data = line.get("kind"), line.get("data") or {}
        if kind == "turn":
            out += head_md(data)
        elif kind == "context":
            out += context_md(data)
        elif kind == "sections":
            body += sections_md(data, sections_text)
        elif kind == "request":
            body += request_md(data)
        elif kind == "draft":
            body += draft_md(data)
        elif kind == "tool_result":
            body += tool_md(data)
        elif kind == "check":
            body += check_md(data)
        elif kind == "engine_failed":
            body += [f"### Engine failed: {data.get('failure')} after {data.get('ms')} ms", ""]
        elif kind == "final":
            final = final_md(data)
        elif kind != "step":
            body += [f"### {kind}", "", fence(jdump(data), "json")]
    out += body
    if steps:
        out += ["## Step records (What Bot looked at)", ""]
        out += ["| seq | run | kind | tool | outcome | ms | args | line |", "|---|---|---|---|---|---|---|---|"]
        out += [step_row(l) for l in steps]
        out.append("")
    out += final or ["## What was shown", "", "(no final line: the turn ended early)", ""]
    out += timeline
    return "\n".join(out)


def as_html(title: str, markdown: str) -> str:
    """The page as plain HTML: the Markdown kept readable inside <pre>,
    so no Markdown library is needed."""
    return (
        "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\">"
        f"<title>{html.escape(title)}</title>"
        "<style>body{font:14px/1.5 -apple-system,system-ui,sans-serif;max-width:1100px;margin:2em auto;padding:0 1em}"
        "pre{white-space:pre-wrap;word-break:break-word}</style></head><body>"
        f"<pre>{html.escape(markdown)}</pre></body></html>\n"
    )


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("log", type=Path)
    pick = ap.add_mutually_exclusive_group()
    pick.add_argument("--turn", help="the turn's id (bt-…)")
    pick.add_argument("--last", action="store_true", help="the last turn (the default)")
    ap.add_argument("--list", action="store_true", help="list the turns and their questions")
    ap.add_argument("--html", action="store_true", help="write HTML instead of Markdown")
    ap.add_argument("--sections", action="store_true", help="also print each request's sections' text")
    ap.add_argument("-o", "--out", type=Path, help="write here instead of stdout")
    args = ap.parse_args(argv)

    turns = read_turns(args.log)
    if not turns:
        print("no turns in the log", file=sys.stderr)
        return 1
    if args.list:
        for tid, lines in turns.items():
            q = next((l["data"].get("question") for l in lines if l.get("kind") == "turn"), None)
            print(f"{tid}\t{len(lines)} steps\t{q}")
        return 0
    tid = args.turn or list(turns)[-1]
    if tid not in turns:
        print(f"no turn {tid} (try --list)", file=sys.stderr)
        return 1
    text = page(tid, turns[tid], args.sections)
    if args.html:
        text = as_html(f"Bot turn {tid}", text)
    if args.out:
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
