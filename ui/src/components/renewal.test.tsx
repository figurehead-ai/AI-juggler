import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AccountSettingsSection } from "../pages/account/Settings";
import { RenewalAnnouncer } from "./indicator";
import { renewalLabel, renewalRowVisible } from "../lib/renewal";
import { sortSessions } from "../lib/railview";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import * as subs from "../lib/ipc/subscriptions";
import { loadSubscriptions, staleSubscriptions } from "../lib/subscriptions";
import { served } from "../test/fixtures";

/**
 * AJ-E411 evidence (D-12): the renewal-date states at every threshold
 * boundary, the user-entered-only editor, the row chip rule, the
 * once-per-day polite announcement, and the Needs-me tie-break that
 * never outranks a live blocked agent.
 */

vi.mock("./TerminalView", () => ({
  TerminalView: ({ id }: { id: string; title: string }) => <div data-terminal-id={id} />,
}));

const setRenewalMock = vi.fn(async (_id: string, _date: string | null) => {
  throw new Error("not wired in this test");
});

const NOW = new Date("2026-10-14T12:00:00").getTime();

function daysOut(days: number): string {
  const target = new Date(NOW + days * 86_400_000);
  const pad = (value: number) => String(value).padStart(2, "0");
  return `${target.getFullYear()}-${pad(target.getMonth() + 1)}-${pad(target.getDate())}`;
}

function account(overrides: Partial<AccountInfo> = {}): AccountInfo {
  return {
    id: "a1",
    provider: "claude-code",
    label: "Work Max",
    plan: null,
    login_state: "logged_in",
    cleanup_opt_in: false,
    preview_opt_in: false, in_place: false,
    renewal_date: null,
    ...overrides,
  };
}

function instance(id: string, overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id,
    launch_recipe_id: "p-1",
    adopted: false,
    provider: "claude-code",
    account_id: "a1",
    account_label: "Work Max",
    model: null,
    launch_model: null,
    running_model: null,
    model_source: null === null ? "unknown" : "launch",
    status: "running",
    quota: null,
    tokens: null,
    cpu_pct: null,
    rss_bytes: null,
    child_count: null,
    subtask_count: null,
    git_branch: null,
    git_dirty_count: null,
    needs_attention: null,
    attention: null,
    started_at_ms: NOW - 3_600_000,
    last_activity_ms: NOW,
    machine_id: "this-mac",
    cwd: "/w/x",
    kind: "terminal",
    isolation_label: null,
    project_id: null,
    conversation_id: null,
    ...overrides,
  });
}

/** D-62: renewal is in a CLI App's Settings (its folder's section). */
function accountShell(row: AccountInfo) {
  return render(<AccountSettingsSection account={row} now={NOW} />);
}

afterEach(cleanup);
beforeEach(() => {
  setRenewalMock.mockClear();
  localStorage.clear();
});

describe("AJ-E411 threshold labels (TS mirror of renewal.rs)", () => {
  it("renders every boundary tier with the exact copy", () => {
    expect(renewalLabel(null, NOW)).toBeNull(); // unknown, never guessed
    // A date as every date is said, never the stored ISO string.
    expect(renewalLabel(daysOut(15), NOW)).toEqual({ tier: "date", text: "Renews 29 Oct" });
    expect(renewalLabel("2027-01-05", NOW)?.text).toBe("Renews 5 Jan 2027");
    expect(renewalLabel(daysOut(14), NOW)?.text).toBe("Renews in 14 days");
    expect(renewalLabel(daysOut(8), NOW)?.tier).toBe("countdown");
    expect(renewalLabel(daysOut(7), NOW)).toEqual({ tier: "warning", text: "Renews in 7 days" });
    expect(renewalLabel(daysOut(2), NOW)?.text).toBe("Renews in 2 days");
    expect(renewalLabel(daysOut(1), NOW)).toEqual({ tier: "warning", text: "Renews tomorrow" });
    expect(renewalLabel(daysOut(0), NOW)).toEqual({ tier: "danger", text: "Renewal date passed" });
    expect(renewalLabel(daysOut(-1), NOW)?.text).toBe("Renewal date passed");
    // Row visibility: only at <= 7 days (Req.2/Req.5).
    expect(renewalRowVisible(renewalLabel(daysOut(8), NOW))).toBe(false);
    expect(renewalRowVisible(renewalLabel(daysOut(7), NOW))).toBe(true);
    expect(renewalRowVisible(renewalLabel(daysOut(0), NOW))).toBe(true);
  });
});

describe("AJ-E411 an App's renewal states + editor (its Settings)", () => {
  it("renders Expiry: unknown when no date exists", () => {
    const { container } = accountShell(account());
    expect(container.querySelector('[data-testid="account-renewal"]')!.textContent).toContain(
      "Expiry: unknown",
    );
  });

  it("renders the date-only and countdown states as text, within 7 days the quiet note chip (H35)", () => {
    const cases: Array<[string, string, string]> = [
      [daysOut(20), "Renews 3 Nov", "plain"],
      [daysOut(10), "Renews in 10 days", "plain"],
      [daysOut(6), "Renews in 6 days", "warning"],
      [daysOut(0), "Renewal date passed", "danger"],
    ];
    for (const [date, text, kind] of cases) {
      cleanup();
      const { container } = accountShell(account({ renewal_date: date }));
      const node = container.querySelector('[data-testid="account-renewal"]')!;
      expect(node.textContent).toContain(text);
      // A renewal is a note (L1): never amber or red, whatever its tier.
      expect(node.querySelector("[class*='warning'], [class*='danger']")).toBeNull();
      const chip = node.querySelector<HTMLElement>("[data-testid='renewal-chip']");
      if (kind === "plain") {
        expect(chip).toBeNull(); // no chip before the threshold
      } else {
        expect(chip?.dataset.tier).toBe(kind);
      }
    }
  });

  it("hosts the editor: labelled date field (the shared one, A8), Clear, and the D-12 helper text", () => {
    const { container } = accountShell(account({ renewal_date: daysOut(6) }));
    const editor = container.querySelector('[data-testid="renewal-editor"]')!;
    // A8: the shared DateField, never the system date control.
    expect(editor.querySelector("input[type='date']")).toBeNull();
    const input = editor.querySelector("input") as HTMLInputElement;
    expect(input).not.toBeNull();
    expect(input.getAttribute("id")).toBe("renewal-a1");
    expect(editor.querySelector(`label[for="renewal-a1"]`)!.textContent).toBe(
      "Renewal date (optional)",
    );
    expect(editor.textContent).toContain("Entered by you - AI Juggler does not read billing");
    expect(input.dataset.value).toBe(daysOut(6));
    expect([...editor.querySelectorAll("button")].some((button) => button.textContent?.includes("Clear"))).toBe(true);
  });

});

describe("AJ-E411 once-per-day polite announcement", () => {
  it("announces a crossing account once per local day, not on every tick", () => {
    const expiring = account({ renewal_date: daysOut(3) });
    const { rerender, container } = render(<RenewalAnnouncer accounts={[expiring]} now={NOW} />);
    expect(container.querySelector('[data-testid="renewal-announcer"]')!.textContent).toContain(
      "Work Max renewal: Renews in 3 days",
    );
    // Same-day re-render: no repeat.
    rerender(<RenewalAnnouncer accounts={[expiring]} now={NOW + 60_000} />);
    expect(container.querySelector('[data-testid="renewal-announcer"]')!.textContent).toBe("");
    // Far-future account: never announced.
    cleanup();
    const { container: quiet } = render(
      <RenewalAnnouncer accounts={[account({ renewal_date: daysOut(30) })]} now={NOW} />,
    );
    expect(quiet.querySelector('[data-testid="renewal-announcer"]')!.textContent).toBe("");
  });

  it("D-62: a renewal is the Account's, announced once by its name, after the accounts are read", async () => {
    localStorage.clear();
    const spy = vi.spyOn(subs, "subscriptionsList").mockResolvedValue([
      {
        key: "k-work", account_id: "acct:anthropic:work", name: null, display_name: "Claude Max 20x", tool: "claude-code", state: "signed_in",
        email: null, organisation: null, reason: null, plan: "max-20x", renewal_date: null, fee_usd: null, differs: [], choices: [],
        profiles: ["a1", "a2"].map((id) => ({ id, label: id, folder: `~/.claude-${id}`, plan: null, renewal_date: null, fee_usd: null })),
      },
    ]);
    await loadSubscriptions(true);
    const onAccount = { renewal_date: daysOut(3), subscription_id: "acct:anthropic:work" };
    const { container } = render(
      <RenewalAnnouncer accounts={[account(onAccount), account({ ...onAccount, id: "a2", label: "Personal" })]} now={NOW} />,
    );
    const announcer = container.querySelector('[data-testid="renewal-announcer"]')!;
    await waitFor(() => expect(announcer.textContent).toBe("Claude Max 20x renewal: Renews in 3 days"));
    expect(announcer.textContent).not.toContain("Work Max");
    spy.mockRestore();
    staleSubscriptions();
  });
});

describe("AJ-E411 Needs-me tie-break (Req.5)", () => {
  const rows: InstanceInfo[] = [
    instance("plain-running"),
    instance("expiring-account", { account_id: "a-expiring" }),
  ];
  const accounts: AccountInfo[] = [
    account({ id: "a1" }),
    account({ id: "a-expiring", renewal_date: daysOut(5) }),
  ];

  it("an expiring account rises among equal-severity peers", () => {
    const ordered = sortSessions(rows, "needs", {}, NOW, [], accounts);
    expect(ordered[0]!.id).toBe("expiring-account");
  });

  it("expiry never outranks a live blocked agent", () => {
    const failed = instance("failed-agent", { status: "failed", needs_attention: "failed" });
    const ordered = sortSessions([failed, ...rows], "needs", {}, NOW, [], accounts);
    expect(ordered[0]!.id).toBe("failed-agent"); // severity first, always
  });
});
