// 0.5.3 H12: a count of sessions says "sessions", in the rail's words, never "open".
import { describe, expect, it } from "vitest";
import { sessionsCount, sessionsWords } from "./session-count-words";

/** A count written as "open": in a template (`${n} open`), in JSX
 * (`{open} open`, H40: This Mac's head escaped the template-only form as
 * "6 open"), or a literal; not a prop (`open={…}`) nor a boolean
 * attribute after one (`ref={…} open`). */
const COUNT_OPEN = /(\$\{[^}]+\}|(?<!=)\{[^}]+\}|\b\d+) open\b(?!\s*=)|[Nn]othing open|[Nn]one open|[Nn]o session open|(?:\$\{[^}]+\}|\b\d+) sessions are[`"'}\s]*open\b(?!\s+in\b)/g;

const of = (...states: ("working" | "idle" | "asks_you" | "done_review" | "ended")[]) => states.map((state) => ({ state }));

describe("H12 session counts", () => {
  it("count sessions, one rule for every row", () => {
    expect(sessionsCount(1)).toBe("1 session");
    expect(sessionsCount(3)).toBe("3 sessions");
    expect(sessionsWords([])).toBe("No sessions");
    expect(sessionsWords(of("working"))).toBe("1 session working");
    expect(sessionsWords(of("working", "idle", "working"))).toBe("3 sessions · 2 working");
    expect(sessionsWords(of("idle", "idle"))).toBe("2 sessions · idle");
    // A session that asks you isn't idle; its row's mark says it.
    expect(sessionsWords(of("asks_you"))).toBe("1 session");
    expect(sessionsWords(of("asks_you", "working"), 1)).toBe("2 sessions · 1 needs you");
    expect(sessionsWords(of("asks_you", "asks_you"), 2)).toBe("2 sessions · 2 need you");
  });

  it("the guard catches every way a count is written, and no prop", () => {
    const hits = (line: string) => [...line.matchAll(COUNT_OPEN)].map((match) => match[0]);
    expect(hits("label: `${count} open`")).toEqual(["${count} open"]);
    expect(hits('open > 0 ? <span key="open">{open} open</span> : null,')).toEqual(["{open} open"]);
    expect(hits('<span className="font-normal">· {rows.length} open</span>')).toEqual(["{rows.length} open"]);
    expect(hits("3 open")).toEqual(["3 open"]);
    // 0.5.5: the remove sheet's "3 sessions are open" (live ones run).
    expect(hits("title={`${open.length === 1 ? \"A session is\" : `${open.length} sessions are`} open`}")).toHaveLength(1);
    expect(hits("2 sessions are open")).toEqual(["2 sessions are open"]);
    // Open in an app (the restart's "3 sessions are open in it") is a place.
    expect(hits("${open} sessions are`} open in it, none working.")).toEqual([]);
    expect(hits("<Chevron row={row} open={open} onToggle={onToggle} />")).toEqual([]);
    expect(hits('<dialog ref={dialogRef} open aria-modal="true">')).toEqual([]);
  });

  it("no source writes a count as \"N open\", \"Nothing open\" or \"None open\"", () => {
    const sources = import.meta.glob<string>("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true });
    const offenders: string[] = [];
    for (const [path, text] of Object.entries(sources)) {
      if (/\.test\.tsx?$|\/generated\/|\/preview\//.test(path)) continue;
      // Code lines only (a comment may quote old words), and not a task's:
      // "open" is a task's own status ("3 open tasks").
      const lines = text.split("\n").filter((line) => !/^\s*(\*|\/\/|\/\*|\{\/\*)/.test(line) && !/task/i.test(line));
      for (const line of lines) {
        for (const match of line.matchAll(COUNT_OPEN)) offenders.push(`${path}: ${match[0]}`);
      }
    }
    expect(offenders).toEqual([]);
  });
});
