// 0.5.3 H12: a count of sessions says "sessions", in the rail's words, never "open".
import { describe, expect, it } from "vitest";
import { sessionsCount, sessionsWords } from "./session-count-words";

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

  it("no source writes a count as \"N open\", \"Nothing open\" or \"None open\"", () => {
    const sources = import.meta.glob("../**/*.{ts,tsx}", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    const offenders: string[] = [];
    for (const [path, text] of Object.entries(sources)) {
      if (/\.test\.tsx?$|\/generated\/|\/preview\//.test(path)) continue;
      // Code lines only (a comment may quote old words), and not a task's:
      // "open" is a task's own status ("3 open tasks").
      const lines = text.split("\n").filter((line) => !/^\s*(\*|\/\/|\/\*|\{\/\*)/.test(line) && !/task/i.test(line));
      for (const line of lines) {
        for (const match of line.matchAll(/(\$\{[^}]+\}|\b\d+) open\b|[Nn]othing open|[Nn]one open|[Nn]o session open/g)) offenders.push(`${path}: ${match[0]}`);
      }
    }
    expect(offenders).toEqual([]);
  });
});
