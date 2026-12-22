/**
 * 0.5.11: Home's feed holds its posts while Needs you now above it has no
 * final size (CI a11y 6/6: a post moved under the pointer as that place
 * settled, and its Remind me press made no click). Held, the feed is its
 * skeleton and no post; let go, the posts it read meanwhile are drawn.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { FeedHold } from "./HomeFeedSkeleton";

afterEach(cleanup);

const FEED = (
  <section data-testid="home-feed">
    <article data-testid="feed-card">A post</article>
  </section>
);

describe("Home's feed while what is above it settles", () => {
  it("is its skeleton, no post, while held", () => {
    render(<FeedHold held>{FEED}</FeedHold>);
    expect(screen.getByTestId("feed-skeleton")).toBeTruthy();
    expect(screen.queryByTestId("feed-card")).toBeNull();
    expect(screen.getByTestId("home-feed").getAttribute("aria-busy")).toBe("true");
  });

  it("draws its posts once let go", () => {
    const view = render(<FeedHold held>{FEED}</FeedHold>);
    view.rerender(<FeedHold held={false}>{FEED}</FeedHold>);
    expect(screen.getByTestId("feed-card").textContent).toBe("A post");
    expect(screen.queryByTestId("feed-skeleton")).toBeNull();
  });
});
