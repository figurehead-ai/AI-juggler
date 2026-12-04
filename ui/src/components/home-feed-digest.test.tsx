/**
 * AJ-E3712 vitest — the agent digest in Home's feed: its words from the
 * rollup's facts (state words follow the facts; reverted said as
 * reverted; never a pass count beside "not run"), the first lines shown
 * and the rest behind "and N more agents · Q quiet", each name opening
 * its session, and calm ink for every level.
 */
import { cleanup, fireEvent, render, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { HomeFeedDigest } from "./HomeFeedDigest";
import { whenOf } from "./HomeFeedCard";
import { cardsOf } from "../lib/feed-rollup";
import { digestHeader, digestLineWords, digestMoreWords } from "../lib/feed-words";
import { feedItem } from "../preview/feed";
import type { DigestInfo } from "../types/generated/DigestInfo";
import type { DigestLineInfo } from "../types/generated/DigestLineInfo";

afterEach(cleanup);

const line = (name: string, over: Partial<DigestLineInfo> = {}): DigestLineInfo => ({
  session_id: `s-${name}`,
  name,
  author: { provider: null, folder: null, folder_label: null, desktop: false },
  level: 1,
  state: "working",
  notable: false,
  stuck_min: null,
  left_processes: null,
  runway_left: null,
  restarted: false,
  task: null,
  turns: null,
  files: null,
  tests: null,
  passed: null,
  failed: null,
  reverted: false,
  caveat: null,
  quote: null,
  quote_kind: null,
  at_ms: 0,
  ...over,
});

const said = (one: DigestLineInfo) => {
  const words = digestLineWords(one);
  return `${one.name}${words.state}${words.said ?? ""}${words.facts ?? ""}${words.last ?? ""}`;
};

describe("AJ-E3712 — the digest's words", () => {
  it.each([
    [line("web", { level: 3, state: "failed", quote: "The build failed: missing module auth.", quote_kind: "failure" }), "web · failed: “The build failed: missing module auth.”"],
    [line("api", { level: 2, state: "asks", quote: "Should I bump the major version?", quote_kind: "asks" }), "api · asks you: “Should I bump the major version?”"],
    [line("infra", { level: 2, state: "stuck", stuck_min: 15, left_processes: 2 }), "infra · stuck for 15 min · left 2 processes running"],
    [line("parser", { state: "idle", turns: 1, reverted: true, quote: "The new date library broke two callers, so I reverted the whole change.", quote_kind: "last" }), "parser · idle · 1 turn · reverted · last: “The new date library broke two callers, so I reverted the whole change.”"],
    [line("docs", { state: "finished", tests: "passed", passed: 52, files: 3 }), "docs · finished · 3 files changed · tests passed (52)"],
    [line("ui", { state: "working" }), "ui · working"],
    [line("svc", { state: "working", restarted: true }), "svc · working · restarted after a crash"],
    [line("db", { state: "idle", tests: "not_run", caveat: "not_run" }), "db · idle · tests not run"],
    // AJ-E3712: a pool's messages and a task's move on the bus; tests that ran without a count say no count.
    [line("lead", { state: "working", task: "blocked", messages: 2 }), "lead · working · a task blocked · 2 pool messages"],
    [line("calc", { state: "idle", turns: 2, tests: "passed", caveat: "not_done" }), "calc · idle · 2 turns · tests passed · not done"],
    // D-149's map step: the model's pick of the agent's own words, in place of its last words.
    [line("sync", { state: "finished", turns: 1, picked: "Added a flush after the final batch, 14 passed", quote: "Done.", quote_kind: "last" }), "sync · finished · 1 turn · Added a flush after the final batch, 14 passed"],
  ])("%#: says the facts it holds", (one, words) => {
    expect(said(one)).toBe(words);
  });

  it("never puts a pass count beside 'not run', nor a caveat the facts don't hold", () => {
    const ran = said(line("x", { tests: "passed", passed: 4, caveat: "not_run" }));
    expect(ran).toContain("tests passed (4)");
    expect(ran).not.toContain("not run");
    for (const one of [line("a", { state: "failed", level: 3 }), line("b", { reverted: true })]) {
      expect(said(one)).not.toMatch(/partly done|!|\bI\b/);
    }
  });

  it("counts sessions and folds the rest with the quiet ones", () => {
    expect(digestHeader({ lines: [line("a")] })).toBe("1 session");
    expect(digestHeader({ lines: [line("a"), line("b")] })).toBe("2 sessions");
    expect(digestMoreWords(3, 2)).toBe("and 3 more sessions · 2 quiet");
    expect(digestMoreWords(1, 0)).toBe("and 1 more session");
    expect(digestMoreWords(0, 0)).toBeNull();
  });
});

const digest = (count: number, quiet = 0): DigestInfo => ({
  start_ms: 0,
  end_ms: 1_000,
  lines: Array.from({ length: count }, (_, i) => line(`agent${i + 1}`, i === 0 ? { level: 3, state: "failed" } : {})),
  shown: Math.min(6, count),
  quiet,
  ai: false,
});

describe("AJ-E3712 — the digest item", () => {
  const item = feedItem({ id: "d:1", at_ms: 1_000, kind: "agent_digest", category: "digest" });

  it.each([1, 3, 7])("with %i sessions shows at most six, the rest behind one fold", (count) => {
    const onOpen = vi.fn();
    const { getByTestId, queryByTestId } = render(<HomeFeedDigest item={item} digest={digest(count, 2)} when="10:45 AM" onOpen={onOpen} />);
    expect(getByTestId("digest-header").textContent).toBe(`${count} ${count === 1 ? "session" : "sessions"} changed:`);
    expect(within(getByTestId("digest-lines")).getAllByTestId("digest-line")).toHaveLength(Math.min(6, count));
    if (count > 6) {
      const more = getByTestId("digest-more");
      expect(more.textContent).toBe("and 1 more session · 2 quiet");
      fireEvent.click(more);
      expect(within(getByTestId("digest-lines")).getAllByTestId("digest-line")).toHaveLength(count);
      expect(queryByTestId("digest-more")).toBeNull();
    } else {
      expect(getByTestId("digest-quiet").textContent).toBe("2 quiet");
    }
  });

  it("opens an agent's session from its name, and keeps every line in calm ink", () => {
    const onOpen = vi.fn();
    const { getByRole, getByTestId } = render(<HomeFeedDigest item={item} digest={digest(3)} when="10:45 AM" onOpen={onOpen} />);
    fireEvent.click(getByRole("button", { name: "agent1" }));
    expect(onOpen).toHaveBeenCalledWith("s-agent1");
    expect(getByTestId("feed-digest").innerHTML).not.toMatch(/amber|red|danger|warn/);
  });

  it("AJ-E1548 #20: two sessions with one name are told apart, by when each changed", () => {
    const twins: DigestInfo = { start_ms: 0, end_ms: 1_000, lines: [line("api", { session_id: "s-b", at_ms: 900 }), line("api", { session_id: "s-a", at_ms: 400 }), line("web")], shown: 3, quiet: 0, ai: false };
    const { getAllByRole, getByTestId } = render(<HomeFeedDigest item={item} digest={twins} when="10:45 AM" onOpen={() => {}} />);
    expect(getByTestId("digest-header").textContent).toBe("3 sessions changed:");
    expect(getAllByRole("button").map((b) => b.textContent)).toEqual(["api (2)", "api (1)", "web"]);
  });
});

describe("0.5.2 G21: a digest's sessions as the rail says them now", () => {
  const item = feedItem({ id: "d:9", at_ms: 1_000, kind: "agent_digest", category: "digest" });
  it("names each by the rail's name and its state now; one the rail doesn't list keeps the digest's words", () => {
    const made: DigestInfo = {
      start_ms: 0, end_ms: 1_000, shown: 3, quiet: 0, ai: false,
      lines: [line("web", { session_id: "s-1", state: "working", at_ms: 900 }), line("web", { session_id: "s-2", state: "finished", at_ms: 400 }), line("api", { session_id: "s-3", state: "working" })],
    };
    const rail: Record<string, { name: string; state: string }> = {
      "s-1": { name: "Update the summary cell in the report notebook", state: "Idle" },
      "s-2": { name: "Split the cart total into its own module and test it", state: "Finished" },
    };
    const { getAllByTestId, getAllByRole } = render(<HomeFeedDigest item={item} digest={made} when="6:44 PM" onOpen={() => {}} live={(id) => rail[id] ?? null} />);
    expect(getAllByRole("button").map((b) => b.textContent)).toEqual(["Update the summary cell in the report notebook", "Split the cart total into its own module and test it", "api"]);
    expect(getAllByTestId("digest-line").map((l) => l.textContent)).toEqual([
      "Update the summary cell in the report notebook · idle",
      "Split the cart total into its own module and test it · finished",
      "api · working",
    ]);
  });
});

describe("0.5.2 G21: a digest never hides a post", () => {
  const NOW = 10_000_000;
  const MIN = 60_000;
  const done = (session: string, at: number, project: string) =>
    feedItem({ id: `l:${session}`, at_ms: at, kind: "finished", category: "finished", level: 1, coalesce: `s:${session}`, rollup: `v:finished:work:${project}:L1`, rollup_window_ms: 2 * 3_600_000, scope: "f:work", subject: project, target: { session_id: session } });
  const told: DigestInfo = { start_ms: NOW - 3 * MIN, end_ms: NOW - MIN, lines: [line("web", { session_id: "s-web", state: "finished" }), line("api", { session_id: "s-api1", state: "finished" }), line("api", { session_id: "s-api2", state: "finished" })], shown: 3, quiet: 0, ai: false };
  const summary = feedItem({ id: "d:1", at_ms: NOW - MIN, kind: "digest", category: "finished", digest: told });

  it("the finishes its digest tells stay posts beside it, their diff stat and review with them (the RW1 walk: they went into it)", () => {
    const items = [summary, done("s-web", NOW - 2 * MIN, "web"), done("s-api1", NOW - 2 * MIN, "api"), done("s-api2", NOW - 2 * MIN + 5_000, "api"), done("s-old", NOW - 30 * MIN, "docs")];
    const shown = cardsOf(items).flatMap((card) => card.things.flatMap((thing) => thing.items.map((one) => one.id)));
    expect(shown.sort()).toEqual(["d:1", "l:s-api1", "l:s-api2", "l:s-old", "l:s-web"]);
  });

  it("a rollup of two finishes of the same age reads one time, never “2 min–2 min”", () => {
    const [card] = cardsOf([done("s-a", NOW - 2 * MIN, "api"), done("s-b", NOW - 2 * MIN - 10_000, "api")]);
    expect(card!.rolled).toBe(true);
    expect(whenOf(card!, NOW)).toBe("2 min");
    const [apart] = cardsOf([done("s-a", NOW - 2 * MIN, "api"), done("s-b", NOW - 20 * MIN, "api")]);
    expect(whenOf(apart!, NOW)).toMatch(/^20 min–2 min$/);
  });
});

describe("D-157 — a digest line the model wrote", () => {
  it("has This is wrong and its Undo, kept on this Mac, with no AI tag; a rollup line carries neither", () => {
    Reflect.deleteProperty(window, "__AIJ_DIGEST_LINE_WRONG__");
    const item = feedItem({ id: "d:7", at_ms: 1_000, kind: "agent_digest", category: "digest" });
    const ai = line("sync", { state: "finished", picked: "Added a flush after the final batch, 14 passed" });
    const plain = line("docs", { state: "finished", quote: "Done.", quote_kind: "last" });
    const { getAllByTestId, getByTestId, queryByTestId } = render(
      <HomeFeedDigest item={item} digest={{ start_ms: 0, end_ms: 1, lines: [ai, plain], shown: 2, quiet: 0, ai: true, model: "Apple's on-device model" }} when="10:45 AM" onOpen={() => {}} />,
    );
    const [first, second] = getAllByTestId("digest-line");
    const tagged = within(first!).getByTestId("digest-line-ai");
    // D-172: no AI tag; the model's line is plain.
    expect(within(tagged).queryByText("AI")).toBeNull();
    expect(tagged.textContent).toContain("Added a flush after the final batch, 14 passed");
    expect(tagged.textContent).not.toContain("Beta");
    expect(within(second!).queryByTestId("digest-line-ai")).toBeNull();
    expect(within(second!).queryByText("This is wrong")).toBeNull();
    // D-172: nothing about the model on the post's face; who picked the
    // line is on its words' tooltip. No Beta anywhere on the post.
    expect(queryByTestId("digest-ai-by")).toBeNull();
    expect(getByTestId("feed-digest").textContent).not.toContain("Apple's on-device model");
    expect(within(tagged).getByTestId("digest-line-model").getAttribute("title")).toBe("Written by Apple's on-device model, on this Mac.");
    expect(getByTestId("feed-digest").textContent).not.toContain("Summary by");
    expect(getByTestId("feed-digest").textContent).not.toContain("Beta");
    fireEvent.click(getByTestId("digest-line-wrong"));
    expect(window.__AIJ_DIGEST_LINE_WRONG__).toEqual(["d:7:s-sync"]);
    expect(getByTestId("digest-line-wrong-kept").textContent).toContain("kept on this Mac");
    fireEvent.click(within(getByTestId("digest-line-wrong-kept")).getByRole("button", { name: "Undo" }));
    expect(window.__AIJ_DIGEST_LINE_WRONG__).toEqual([]);
    expect(queryByTestId("digest-line-wrong-kept")).toBeNull();
  });
});
