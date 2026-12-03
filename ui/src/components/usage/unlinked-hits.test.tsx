/**
 * 0.5.5 J26 (D-171): limits hit that no record ties to one account show
 * under "Not linked to an account", each once with its time and "account
 * unknown", paged with Show more; with none, nothing shows.
 */
import { afterEach, describe, expect, it } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { UnlinkedHits, unlinkedHitWords } from "./UnlinkedHits";

afterEach(() => {
  delete window.__AIJ_UNLINKED_HITS__;
});

const at = (day: number, hour: number, minute: number) => new Date(2026, 10, day, hour, minute).getTime();

describe("Not linked to an account", () => {
  it("says each hit in plain words, once", () => {
    const words = unlinkedHitWords({ at_ms: at(20, 15, 14), window: "five_hour", resets_at_ms: null }, at(21, 9, 0));
    expect(words).toBe("Nov 20, 3:14 PM · a 5-hour limit was hit · account unknown");
    expect(unlinkedHitWords({ at_ms: at(20, 15, 14), window: "weekly", resets_at_ms: null }, at(21, 9, 0))).toContain("a weekly limit was hit");
  });

  it("shows nothing while there are none", async () => {
    const { container } = render(<UnlinkedHits />);
    await new Promise((done) => setTimeout(done, 0));
    expect(container.firstChild).toBeNull();
    expect(screen.queryByTestId("unlinked-hits")).toBeNull();
  });

  it("lists them newest first, a page at a time", async () => {
    window.__AIJ_UNLINKED_HITS__ = Array.from({ length: 25 }, (_, i) => ({ at_ms: at(20, 12, 59 - i), window: "five_hour", resets_at_ms: null }));
    render(<UnlinkedHits />);
    await waitFor(() => expect(screen.getAllByTestId("unlinked-hit")).toHaveLength(20));
    expect(screen.getByText("Not linked to an account")).toBeTruthy();
    expect(screen.getAllByTestId("unlinked-hit").at(0)?.textContent).toContain("account unknown");
    fireEvent.click(screen.getByTestId("unlinked-hits-more"));
    await waitFor(() => expect(screen.getAllByTestId("unlinked-hit")).toHaveLength(25));
    expect(screen.queryByTestId("unlinked-hits-more")).toBeNull();
  });
});
