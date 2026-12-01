/**
 * AJ-E3706 — a pull request card's own actions: its link opens its own
 * page, and "Check its state" asks the user's own `gh` only when clicked
 * (never on draw), says what it found or why it couldn't in place, and
 * isn't offered once a record keeps the state.
 */
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { feedItem } from "../preview/feed";
import { PrActions } from "./HomeFeedShipped";

const lookUp = vi.hoisted(() => vi.fn());
vi.mock("../lib/ipc/feed", () => ({ feedPrLookUp: lookUp }));

afterEach(() => {
  cleanup();
  lookUp.mockReset();
});

const PR = { host: "github.com", repo: "acme/web-app", number: 142, url: "https://github.com/acme/web-app/pull/142", title: null };
const card = (state: string | null) =>
  feedItem({ id: "n:7", at_ms: 0, kind: "pr", category: "finished", subject: "PR #142", facts: { pr: { ...PR, state } } });

describe("a pull request card's actions", () => {
  it("looks its state up only on the user's click", async () => {
    lookUp.mockResolvedValue({ ...PR, state: "merged" });
    render(<PrActions item={card(null)} />);
    expect(lookUp).not.toHaveBeenCalled();
    const link = screen.getByTestId("feed-pr-link");
    expect(link.getAttribute("href")).toBe(PR.url);
    expect(link.textContent).toBe("↗\u00a0PR #142: Open pull request #142 in web-app on github.com");
    expect(link.getAttribute("title")).toBe("Open pull request #142 in web-app on github.com");
    fireEvent.click(screen.getByTestId("feed-pr-check"));
    expect(lookUp).toHaveBeenCalledTimes(1);
    expect(lookUp).toHaveBeenCalledWith(PR.url);
    await waitFor(() => expect(screen.getByTestId("feed-pr-state").textContent).toBe("Merged"));
    expect(screen.queryByTestId("feed-pr-check")).toBeNull();
  });

  it("says why it couldn't, and the link still opens", async () => {
    lookUp.mockRejectedValue(new Error("Looking it up needs GitHub's own command line, gh, on this computer; the link still opens"));
    render(<PrActions item={card(null)} />);
    fireEvent.click(screen.getByTestId("feed-pr-check"));
    await waitFor(() => expect(screen.getByTestId("feed-pr-state").textContent).toContain("needs GitHub's own command line"));
    expect(screen.getByTestId("feed-pr-link")).toBeTruthy();
  });

  it("offers no look-up once a record keeps the state", () => {
    render(<PrActions item={card("merged")} />);
    expect(screen.queryByTestId("feed-pr-check")).toBeNull();
    expect(lookUp).not.toHaveBeenCalled();
  });
});
