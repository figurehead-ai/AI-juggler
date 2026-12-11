/**
 * AJ-E3612 (D-117, COL-4) — Settings › Accounts › Renewal dates: an
 * Account whose Apps said different dates is a choice to make some day;
 * no work waits on it, so the row says it as a note (L1: the quiet info
 * glyph beside ink-2 words), never in amber, with Choose… beside it.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { AccountRenewalRow } from "./AccountRenewalRow";
import type { SubscriptionInfo } from "../../lib/subscriptions";

const SUB: SubscriptionInfo = {
  key: "work",
  account_id: "acct:work",
  display_name: "Work",
  tool: "claude-code",
  state: "signed_in",
  email: null,
  organisation: null,
  reason: null,
  profiles: [
    { id: "f-work", label: "work", folder: "~/.config/work", plan: null, renewal_date: "2026-12-01", fee_usd: null },
    { id: "f-team", label: "team-a", folder: "~/.config/team-a", plan: null, renewal_date: "2026-12-09", fee_usd: null },
  ],
  plan: null,
  renewal_date: null,
  fee_usd: null,
  differs: ["renewal"],
  choices: [],
};

afterEach(cleanup);

describe("a renewal its Apps said differently", () => {
  it("is a note beside Choose…, never amber", () => {
    render(<AccountRenewalRow sub={SUB} onChanged={() => undefined} />);
    const note = screen.getByTestId("settings-renewal-differs");
    expect(note.textContent).toBe("Its apps have different dates");
    expect(note.dataset.level).toBe("1");
    expect(note.className).toContain("text-ink-2");
    expect(note.outerHTML).not.toMatch(/text-warning|text-danger/);
    expect(note.querySelector("svg")?.getAttribute("class")).toContain("text-muted");
    expect(screen.getByTestId("settings-renewal-choose").textContent).toContain("Choose one…");
  });
});
