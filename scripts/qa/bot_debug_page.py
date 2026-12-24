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

Every section is printed in full, nothing summarised away, so an AI reviewer
can read the page whole; one layout table counts what the log holds. The page
never judges the answer or matches facts: reviewers do that in their own
words. Markdown by default; --html wraps the same page in a plain HTML file. With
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
            if ex.get("said_left_out") or not (ex.get("said") or "").strip():
                why = ex.get("said_left_out") or "Bot's answer left out (the log gives no reason)"
                out.append(f"- ({ago}) asked: {ex.get('asked')!r}; {why}")
            else:
                out.append(f"- ({ago}) asked: {ex.get('asked')!r}; Bot said: {ex.get('said')!r}")
    else:
        out.append("- (none: the first question of this topic)")
    out.append("")
    if data.get("thread_records"):
        out += ["**Records talked about**", ""]
        out += [
            f"- {r.get('kind')} `{r.get('id')}`: {r.get('title')}" + (f" ({r['from']})" if r.get("from") else "")
            for r in data["thread_records"]
        ]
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
    budgets = data.get("budgets") or []
    if budgets:
        out += ["| Block | Budget (tokens) | Took (tokens) |", "|---|---|---|"]
        out += [f"| {b.get('section')} | {b.get('budget')} | {b.get('tokens')} |" for b in budgets]
        out.append("")
    left = data.get("left_out") or []
    if left:
        out += ["Left out of this request:", ""]
        out += [f"- [{l.get('section')}] {l.get('why')}: {l.get('item')}" for l in left]
        out.append("")
    if data.get("send_back"):
        sb = data["send_back"]
        out += ["**Send-back note carried by this request**", "", fence(sb.get("sent") or sb.get("told") or "")]
    if show_text:
        for s in data.get("sections") or []:
            out += [f"<details><summary>{s.get('name')}</summary>", "", fence(s.get("text") or ""), "</details>", ""]
    return out


def left_out_md(data: dict) -> list[str]:
    items = data.get("items") or []
    by = data.get("by")
    if not items:
        return []
    head = f"### Found but left out ({by}, {len(items)})"
    extra = []
    for k in ("best", "bar", "share_tokens", "most_items"):
        if data.get(k) is not None:
            v = data[k]
            extra.append(f"{k} {v:.3f}" if isinstance(v, float) else f"{k} {v}")
    out = [head, ""]
    if extra:
        out += ["; ".join(extra), ""]
    out += ["| Record / section | Why | Score | Bar | Seed (how found) | Path | Tier |", "|---|---|---|---|---|---|---|"]
    for i in items:
        score = i.get("score")
        bar = i.get("bar")
        fmt = lambda v: f"{v:.3f}" if isinstance(v, (int, float)) else ""
        out.append(
            f"| `{i.get('key')}` | {i.get('why')} | {fmt(score)} | {fmt(bar)} | {seed_of(i)} | {path_of(i)} | {i.get('tier') or ''} |"
        )
    out.append("")
    return out


def seed_of(item: dict) -> str:
    if item.get("seed") is None:
        return ""
    return f"`{item.get('seed')}` ({item.get('via')})"


def path_of(item: dict) -> str:
    path = item.get("path") or []
    if not path:
        return "the seed itself"
    rule = f" (rule {item.get('rule')})" if item.get("rule") else ""
    return " · ".join(f"`{p}`" for p in path) + rule


def walk_md(data: dict) -> list[str]:
    seeds = data.get("seeds") or {}
    out = ["### The walk: seeds and what went in (world_walk)", ""]
    fmt = lambda v: f"{v:.3f}" if isinstance(v, (int, float)) else ""
    given = seeds.get("given") or []
    matched = seeds.get("matched") or []
    found = seeds.get("found") or []
    out.append("Given by the app (key, weight): " + (", ".join(f"`{k}` {fmt(w)}" for k, w in given) or "none"))
    out.append("Matched by memory recall (key, score): " + (", ".join(f"`{k}` {fmt(w)}" for k, w in matched) or "none"))
    out.append("")
    out += ["Seeds the walk started from:", "", "| Seed | Relevance | How found |", "|---|---|---|"]
    out += [f"| `{f.get('key')}` | {fmt(f.get('relevance'))} | {f.get('via')} |" for f in found]
    out.append("")
    kept = data.get("kept") or []
    out.append(f"best {fmt(data.get('best'))}; bar {fmt(data.get('bar'))}; share_tokens {data.get('share_tokens')}; most_items {data.get('most_items')}")
    out.append("")
    if not kept:
        return out + ["Nothing the walk reached went into the context.", ""]
    out += [f"Went into the context ({len(kept)}):", "", "| Record | Said why | Score | Tokens | Seed (how found) | Path | Tier |", "|---|---|---|---|---|---|---|"]
    for i in kept:
        out.append(
            f"| `{i.get('key')}` | {i.get('said')} | {fmt(i.get('score'))} | {i.get('tokens')} | {seed_of(i)} | {path_of(i)} | {i.get('tier') or ''} |"
        )
    out.append("")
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


def fault_md(f: dict) -> list[str]:
    out = [f"- **{f.get('class')}**: {f.get('sentence')}"]
    if f.get("said"):
        out.append(f"  - said: \u201c{f['said']}\u201d")
    given = [l for l in (f.get("given") or "").split("\n") if l]
    out += [f"  - given: {l}" for l in given] or ["  - given: (nothing)"]
    return out


def judged_md(data: dict) -> list[str]:
    """Bot v3 §3.6's tiers on one draft: the route taken, each fault with
    its sentence and given line, what each check found, both drafts."""
    out = [f"### Tiers: **{data.get('route')}** ({data.get('site')}, after {data.get('redrafts')} redrafts)", ""]
    out += ["Draft:", "", fence(data.get("draft") or ""), ""]
    if data.get("first_draft"):
        out += ["First draft:", "", fence(data["first_draft"]), ""]
    for tier in ("hard", "notes"):
        faults = data.get(tier) or []
        if faults:
            out += [f"{'Hard' if tier == 'hard' else 'Notes'} ({len(faults)}):", ""]
            for f in faults:
                out += fault_md(f)
            out.append("")
    found = data.get("found") or []
    if found:
        out += ["What each check found:", "", "| what | sentence | said | line |", "|---|---|---|---|"]
        cell = lambda v: str(v or "").replace("|", "/").replace("\n", " ")
        out += [f"| {cell(s.get('what'))} | {cell(s.get('sentence'))} | {cell(s.get('said'))} | {cell(s.get('line'))} |" for s in found]
        out.append("")
    if data.get("fix_it"):
        out += ["Fix-it note sent back:", "", fence(data["fix_it"]), ""]
    return out


def judged_open_md(data: dict) -> list[str]:
    out = [f"### Note still open when the answer shipped ({data.get('site')}, after {data.get('redrafts')} redrafts)", ""]
    return out + fault_md(data.get("note") or {}) + [""]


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


def layout_md(lines: list[dict]) -> list[str]:
    """One table of what the turn's log holds, counted: layout only, never
    a judgement of the answer (AI reviewers read the page and judge)."""
    of = lambda kind: [l.get("data") or {} for l in lines if l.get("kind") == kind]
    head = (of("turn") or [{}])[0]
    ctx = (of("context") or [{}])[0]
    sections = of("sections")
    requests = of("request")
    drafts = of("draft")
    checks = of("check")
    tools = of("tool_result")
    left = of("left_out")
    final = (of("final") or [{}])[0]
    thread = head.get("thread") or []
    ages = ", ".join(f"{e.get('age_s')} s" for e in thread) or "none"
    instr_cut = sum(
        1 for s in sections
        for c in (s.get("cut") or []) if c.get("section") in ("instructions", "tuning", "tools") and c.get("items_cut")
    ) + sum(1 for s in sections if set(s.get("dropped") or []) & {"instructions", "tuning", "tools"})
    sec_left = sum(len(s.get("left_out") or []) for s in sections)
    found_left = sum(len(l.get("items") or []) for l in left)
    offered = (requests[0].get("offered") if requests else None) or []
    verdicts = ", ".join(str(c.get("verdict")) for c in checks) or "none"
    size = sum(len(json.dumps(l, ensure_ascii=False)) for l in lines)
    rows = [
        ("System prompt", f"version {head.get('prompt_version')}; {len(requests)} requests; instruction parts cut or dropped: {instr_cut}"),
        ("Conversation", f"{len(thread)} earlier exchanges (ages: {ages}); ledger lines {len(head.get('ledger') or [])}"),
        ("User block", f"{len(ctx.get('you') or [])} lines; memories matched {len(head.get('memories_matched') or [])}, linked {len(head.get('memories_linked') or [])}"),
        ("Smart context", f"{len(ctx.get('context') or [])} lines; seeded by {len(ctx.get('seeded') or [])} steps; found but left out {found_left}"),
        ("Request sections", f"{len(sections)} assembled; items left out for room {sec_left}"),
        ("Tools", f"offered at first step {len(offered)}; called {len(tools)} ({', '.join(t.get('tool') or '' for t in tools) or 'none'})"),
        ("Drafts and checks", f"{len(drafts)} drafts; checks: {verdicts}"),
        ("Shown", f"path {final.get('path')}; outcome {final.get('outcome')}"),
        ("Time and size", f"{max((l.get('t_ms') or 0) for l in lines)} ms; {len(lines)} log lines, {size} bytes"),
    ]
    out = ["## Layout (counts only)", "", "| Part | What the log holds |", "|---|---|"]
    out += [f"| {k} | {v} |" for k, v in rows]
    out.append("")
    return out


def page(turn_id: str, lines: list[dict]) -> str:
    out = [f"# Bot turn `{turn_id}`", ""]
    out.append(
        "Laid out from Bot debug log only, for a reviewer to read whole: the question and the "
        "conversation first, then every section in full. Nothing here judges the answer."
    )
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
            out += layout_md(lines)
        elif kind == "context":
            out += context_md(data)
        elif kind == "walk":
            out += walk_md(data)
        elif kind == "left_out":
            out += left_out_md(data)
        elif kind == "sections":
            body += sections_md(data, True)
        elif kind == "request":
            body += request_md(data)
        elif kind == "draft":
            body += draft_md(data)
        elif kind == "tool_result":
            body += tool_md(data)
        elif kind == "check":
            body += check_md(data)
        elif kind == "judged":
            body += judged_md(data)
        elif kind == "judged_open":
            body += judged_open_md(data)
        elif kind == "code_edit":
            after = data.get("after") or ""
            body += [f"### Code edit: {data.get('edit')}" + ("" if after else " (sentence left out)"), "",
                     "Before:", "", fence(data.get("before") or ""), ""]
            body += ["After:", "", fence(after), ""] if after else []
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
    text = page(tid, turns[tid])
    if args.html:
        text = as_html(f"Bot turn {tid}", text)
    if args.out:
        args.out.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
