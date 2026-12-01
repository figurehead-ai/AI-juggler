/**
 * AJ-E3602 R5 (D-117 rule 5): the flood rule's groups and words, and the
 * count's budget (≤ 1 ms for 500 items, no extra read).
 */
import { describe, expect, it } from "vitest";
import { counted, attentionLevel, type AttentionLevel } from "./attention";
import { FLOOD_PAST, floodOf, floodParts, groupWords } from "./needs-flood";

type Thing = { kind: string; level: AttentionLevel };
const of = (kind: string, n: number): Thing[] => Array.from({ length: n }, () => ({ kind, level: attentionLevel({ need: kind }) }));
const flood = (things: Thing[], total?: number) => floodOf(things, (thing) => thing.level, (thing) => thing.kind, total);

describe("the flood rule (AJ-E3602 R5)", () => {
  it("is past five that count: five is none, notes never count toward it", () => {
    expect(FLOOD_PAST).toBe(5);
    expect(flood([...of("asks", 3), ...of("stuck", 2)])).toBeNull();
    expect(flood([...of("asks", 3), ...of("stuck", 2), ...of("review", 4)])).toBeNull();
    expect(flood([...of("asks", 4), ...of("stuck", 2)])).not.toBeNull();
    // A count that holds needs listed elsewhere (a sign-in in its own entry).
    expect(flood(of("asks", 5), 6)).not.toBeNull();
  });

  it("groups what waits by kind, most first, and never groups what broke", () => {
    const result = flood([...of("limit", 1), ...of("stuck", 2), ...of("asks", 4), ...of("failed", 1), ...of("review", 3)])!;
    expect(result.broken).toHaveLength(1);
    expect(result.groups.map((group) => group.words)).toEqual(["4 ask you", "2 probably stuck", "1 limit reached"]);
    expect(result.groups.flatMap((group) => group.items).every((thing) => thing.level === 2)).toBe(true);
    expect(floodParts(result, (thing) => thing.kind)).toBe("1 stopped with an error, 4 ask, 2 probably stuck, 1 limit");
  });

  it("keeps the list's order between groups of one size", () => {
    const result = flood([...of("stuck", 1), ...of("cap", 1), ...of("message", 1), ...of("task", 1), ...of("signin", 1), ...of("resume", 1)])!;
    expect(result.groups.map((group) => group.kind)).toEqual(["stuck", "cap", "message", "task", "signin", "resume"]);
  });

  it("says one and many in plain words, a kind it doesn't know as one that needs you", () => {
    expect(groupWords("asks", 1)).toEqual({ words: "1 asks you", short: "1 asks" });
    expect(groupWords("limit", 2)).toEqual({ words: "2 limits reached", short: "2 limits" });
    expect(groupWords("message", 3)).toEqual({ words: "3 messages from agents", short: "3 messages" });
    expect(groupWords("something-new", 2)).toEqual({ words: "2 need you", short: "2 others" });
  });

  it("works the count and the flood out for 500 items in 1 ms or less (the performance budget)", () => {
    const kinds = ["asks", "stuck", "limit", "failed", "review", "quota", "message", "signin"];
    const items = Array.from({ length: 500 }, (_, i) => ({ kind: kinds[i % kinds.length]!, left: i % 30, live: i % 2 }));
    const run = () => {
      const levels = items.map((item) => ({ kind: item.kind, level: attentionLevel({ need: item.kind, left: item.left, liveSessions: item.live }) }));
      const count = levels.filter((thing) => counted(thing.level)).length;
      return { count, flood: flood(levels) };
    };
    run();
    let best = Number.POSITIVE_INFINITY;
    for (let i = 0; i < 20; i += 1) {
      const start = performance.now();
      run();
      best = Math.min(best, performance.now() - start);
    }
    expect(run().count).toBeGreaterThan(5);
    expect(best).toBeLessThanOrEqual(1);
  });
});
