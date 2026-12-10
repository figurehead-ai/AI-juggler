import type { JSX } from "react";
import { describe, expect, it } from "vitest";
import { render, waitFor } from "@testing-library/react";
import { TierToggles } from "../pages/AccountPage";

/**
 * AJ-E508: the per-Account tier toggles — TWO separate switches
 * with the exact labels (Req.4), both off by default, never bundled.
 * AJ-E3619 (rank 7): switch rows (each takes effect at once, TGL-1),
 * each with its one line of why.
 */

const inList = (node: JSX.Element) => <ul>{node}</ul>;

describe("TierToggles (AJ-E508)", () => {
  it("renders both exact labels as switches, off by default, and loads the persisted state", async () => {
    // The bridge's mock path reads this seam (no backend in jsdom).
    (window as unknown as Record<string, unknown>).__AIJ_CLEANUP_TIERS__ = {
      tier1_opt_in: true,
      tier2_opt_in: false,
    };
    const view = render(inList(<TierToggles accountId="acc-1" initial={false} />));
    expect(view.getByTestId("account-cleanup-toggle").textContent).toContain("Automatically tidy left-behind dev servers");
    expect(view.getByTestId("account-tier2-toggle").textContent).toContain("Tidy after a session crashes");
    // Loads the persisted truth once mounted.
    await waitFor(() => expect(view.getByTestId("account-cleanup-toggle-switch").getAttribute("aria-checked")).toBe("true"));
    expect(view.getByTestId("account-tier2-toggle-switch").getAttribute("aria-checked")).toBe("false");
    view.unmount();
    delete (window as unknown as Record<string, unknown>).__AIJ_CLEANUP_TIERS__;
  });

  it("keeps the explanatory copy honest (exclusions + audit + both-off default + Undo)", () => {
    const view = render(inList(<TierToggles accountId="acc-1" initial={false} />));
    const text = view.container.textContent ?? "";
    expect(text).toContain("stops the dev servers and file watchers it left running, 1 minute later");
    expect(text).toContain("Both are off until you turn them on");
    expect(text).toContain("never touched");
    expect(text).toContain("every stop is logged");
    expect(text).not.toMatch(/\bD-\d{2}\b/);
    expect(text).toContain("30 seconds later, unless you choose Undo");
    view.unmount();
  });
});
