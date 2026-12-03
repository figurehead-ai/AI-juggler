import { describe, expect, it } from "vitest";
import { lookedWords } from "./bot-words";

describe("Looked at, for a run (ADR-0040 §10)", () => {
  it("counts the records and the steps the loop read, by code", () => {
    const at = 1_000_000;
    expect(lookedWords({ reach: "run", scope: null, memories: 0, run: "j-1", steps: 3, records: 12 }, at, at)).toBe("12 records in 3 steps · just now");
    expect(lookedWords({ reach: "run", scope: null, memories: 1, run: "j-1", steps: 1, records: 1 }, at, at)).toBe("1 record in 1 step, and 1 memory · just now");
  });
});

describe("Looked at, for a count (0.5.5 J16)", () => {
  it("says what was counted and as of when, never an age", () => {
    const at = new Date(2026, 11, 2, 10, 42).getTime();
    const counted = lookedWords({ reach: "counted", scope: null, memories: 0, counted: "accounts" }, at, at + 86_400_000);
    expect(counted).toMatch(/^every account · as of yesterday 10:42/);
    expect(counted).not.toContain("ago");
    expect(lookedWords({ reach: "counted", scope: null, memories: 0, counted: "pools" }, at, at + 60_000)).toMatch(/^every pool · as of 10:42/);
    expect(lookedWords({ reach: "counted", scope: null, memories: 0, counted: "apps" }, at, at)).toMatch(/^every App · as of /);
  });
});
