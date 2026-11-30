/**
 * AJ-E3708 R2 vitest — a turn's excerpt of the agent's own words on its
 * post, two lines, then "Show more" in place: a real button (keyboard),
 * named for a screen reader and saying whether it is open; no button when
 * the words fit; the post quotes the excerpt only when its story doesn't
 * already quote those words. Made-up words only.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { ClampedQuote, looksLong } from "./ClampedQuote";
import { HomeFeed } from "./HomeFeed";
import { feedItem } from "../preview/feed";
import { excerptOf } from "../lib/feed-story";
import { forgetFeedLeans } from "../lib/feed-leans";
import { forgetFeedState } from "../lib/feed-state";
import { forgetSharedReads } from "../lib/shared-read";
import type { FeedItemInfo } from "../lib/ipc/feed";

const NOW = Date.now();
type Turn = NonNullable<FeedItemInfo["facts"]["turn"]>;
const TURN: Turn = { request: "Add the export", excerpt: null, question: null, said: null, not_done: null, undone: false, failed_command: null, tests_count: null, tools: [], commands: 0, commands_failed: 0, tests: null, test_runs: 0 };
const APP = { kind: "app", name: null, provider: "claude-code", folder: "acc-lab", folder_label: "work-max", desktop: true, turn_ends: true, app: "app:claude-app:work-max" } as const;
const EXCERPT = "Added the `--json` flag to `tally export`.\nI did not run the tests.\ngit: src/cli/old.rs was reverted";

function post(turn: Partial<Turn>): FeedItemInfo {
  return feedItem({
    id: "c:acc-lab:export", at_ms: NOW - 60_000, kind: "finished", category: "finished", level: 1, coalesce: "c:acc-lab:export",
    subject: "Export", author: APP, facts: { project_id: "p-tally", cwd: "/lab/repos/tally", turn: { ...TURN, ...turn }, changes: null },
    target: { conversation_id: "export", account_id: "acc-lab" },
  });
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

describe("AJ-E3708 R2 — the excerpt's clamp", () => {
  it("short words fit: no Show more", () => {
    render(<ClampedQuote text="Added mul to calc.rs." who="Claude's last reply" />);
    expect(screen.queryByTestId("quote-more")).toBeNull();
    expect(screen.getByTestId("quote-words").className).toContain("line-clamp-2");
  });

  it("three lines: two shown, Show more opens the rest in place, by click and by keyboard", async () => {
    const user = userEvent.setup();
    render(<ClampedQuote text={EXCERPT} who="Claude's last reply" foot={<span>Claude's last reply</span>} />);
    const words = screen.getByTestId("quote-words");
    expect(words.className).toContain("line-clamp-2");
    expect(words.className).toContain("whitespace-pre-line");
    const more = screen.getByRole("button", { name: "Show more of Claude's last reply" });
    expect(more.getAttribute("aria-expanded")).toBe("false");
    expect(more.getAttribute("aria-controls")).toBe(words.id);
    await user.click(more);
    expect(more.getAttribute("aria-expanded")).toBe("true");
    expect(more.getAttribute("aria-label")).toBe("Show less of Claude's last reply");
    expect(words.className).not.toContain("line-clamp-2");
    // Keyboard: the button takes focus and Enter folds it again.
    more.blur();
    await user.tab();
    expect(document.activeElement).toBe(more);
    await user.keyboard("{Enter}");
    expect(more.getAttribute("aria-expanded")).toBe("false");
    expect(words.className).toContain("line-clamp-2");
    await user.keyboard(" ");
    expect(more.getAttribute("aria-expanded")).toBe("true");
  });

  it("guesses long words where the page isn't measured", () => {
    expect(looksLong("one\ntwo")).toBe(false);
    expect(looksLong("one\ntwo\nthree")).toBe(true);
    expect(looksLong("x".repeat(141))).toBe(true);
  });
});

describe("AJ-E3708 R2 — a turn post quotes its excerpt", () => {
  it("the excerpt is quoted unless the story already says those words", () => {
    const item = post({ excerpt: EXCERPT });
    expect(excerptOf(item, [{ text: "rewrote the export." }])).toMatchObject({ kind: "quote", text: EXCERPT });
    const answer = post({ excerpt: "Tag first, then run the Nightly job." });
    expect(excerptOf(answer, [{ text: "replied “Tag first, then run the Nightly job.”" }])).toBeNull();
    expect(excerptOf(post({ excerpt: null }), [])).toBeNull();
  });

  it("on Home: the post shows the agent's words, two lines and Show more", async () => {
    Reflect.set(window, "__AIJ_FEED__", [post({ excerpt: EXCERPT, said: "Added the `--json` flag to `tally export`." })]);
    render(
      <HomeFeed stacked={false} now={NOW} nameOf={() => null} quiet onNewSession={() => undefined} onOpenApp={() => undefined} toReview={0} onReviewAll={() => undefined} scroller={() => null}
        facets={{ projects: [], accounts: [], subscriptions: [], pools: null }} actions={{ open: () => true, review: () => undefined, railOf: () => null }} />,
    );
    const quote = await screen.findByTestId("feed-quote");
    expect(within(quote).getByTestId("quote-words").textContent).toContain("I did not run the tests.");
    expect(within(quote).getByText(/last reply$/u).tagName).toBe("SPAN");
    expect(within(quote).getByRole("button", { name: /^Show more of .+ last reply$/u }).getAttribute("aria-expanded")).toBe("false");
  });
});
