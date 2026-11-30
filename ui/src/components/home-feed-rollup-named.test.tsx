/**
 * 0.5.3 H14 (the SU1 walk): a stand-up rollup's sentence names its first
 * sessions as chips that open them ("work-max had 3 sessions this
 * afternoon: Release checks finished, …"), and the list under it named the
 * same three again. The list holds only the sessions the sentence doesn't
 * name; with none left, there is no list.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
const MIN = 60_000;
type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "Do the thing", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 0, commands_failed: 0, tests: null, test_runs: 0 };
const APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-lab", folder_label: "work-max", desktop: true, turn_ends: true, app: "app:claude-app:work-max" } as const;

/** A finished turn of one session in the shop project, all in one rollup. */
function turn(subject: string, ago: number): FeedItemInfo {
  return feedItem({
    id: `c:acc-lab:${subject}`, at_ms: NOW - ago * MIN, kind: "finished", category: "finished", level: 1, coalesce: `c:acc-lab:${subject}`,
    rollup: "v:finished:acc-lab:shop:L1", rollup_window_ms: 2 * 3_600_000, scope: "f:acc-lab", subject, author: APP,
    facts: { project_id: "p-shop", cwd: "/lab/repos/shop", turn: { ...TURN, said: `I finished ${subject.toLowerCase()}.` }, changes: null },
    target: { conversation_id: subject, account_id: "acc-lab" },
  });
}

function feed() {
  return render(
    <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={() => undefined} onOpenApp={() => undefined} toReview={0} onReviewAll={() => undefined} scroller={() => null}
      facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: () => true, review: () => undefined, railOf: () => null }} />,
  );
}

beforeEach(() => {
  forgetFeedState();
  forgetFeedLeans();
  forgetSharedReads();
});
afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_FEED__");
});

describe("0.5.3 H14 — a stand-up rollup names each session once", () => {
  it("three sessions: the sentence names them, and no list repeats them", async () => {
    Reflect.set(window, "__AIJ_FEED__", [turn("Release checks", 10), turn("Cart endpoints", 30), turn("Login refactor", 50)]);
    feed();
    const card = await screen.findByText(/had 3 sessions/u);
    const post = card.closest<HTMLElement>("[data-testid='feed-card']");
    if (!post) throw new Error("no post around the sentence");
    expect(within(post).queryByTestId("feed-rollup")).toBeNull();
  });

  it("five sessions: the sentence names three, the list only the other two", async () => {
    Reflect.set(window, "__AIJ_FEED__", ["A1", "B2", "C3", "D4", "E5"].map((name, at) => turn(`Session ${name}`, 10 + at * 10)));
    feed();
    const card = await screen.findByText(/had 5 sessions/u);
    const post = card.closest<HTMLElement>("[data-testid='feed-card']");
    if (!post) throw new Error("no post around the sentence");
    const listed = within(post).getAllByTestId("feed-rollup-thing").map((row) => row.querySelector("button")?.textContent);
    expect(listed).toHaveLength(2);
    // Whichever two the sentence leaves out, none of them is named in it.
    const sentence = card.closest("p")?.textContent ?? card.textContent ?? "";
    for (const name of listed) expect(sentence).not.toContain(name ?? "?");
  });
});
