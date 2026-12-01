import { describe, expect, it } from "vitest";
import { lookedWords } from "./bot-words";

describe("Looked at, for a run (ADR-0040 §10)", () => {
  it("counts the records and the steps the loop read, by code", () => {
    const at = 1_000_000;
    expect(lookedWords({ reach: "run", scope: null, memories: 0, run: "j-1", steps: 3, records: 12 }, at, at)).toBe("12 records in 3 steps · just now");
    expect(lookedWords({ reach: "run", scope: null, memories: 1, run: "j-1", steps: 1, records: 1 }, at, at)).toBe("1 record in 1 step, and 1 memory · just now");
  });
});
