/**
 * 0.5.8 (the maintainer's ruling: "Every App is going to be connected to an
 * account, so we can just show apps and include the accounts in the app"):
 * on Home, each App row carries its Account's runway under its status
 * line; two Apps on one Account each show its same room; the row's name
 * and action are described by the runway's line, so focus says it too.
 * The states one by one are home-app-runway.test's.
 */
import { cleanup, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HomeScreen } from "./Home";
import { ConversationsProvider } from "../lib/conversations";
import { DEFAULT_VIEW, resetRailViewCache, setRailView } from "../lib/rail-view";
import { resetSeen } from "../lib/seen";
import { loadSubscriptions, staleSubscriptions } from "../lib/subscriptions";
import { placesConversations } from "../preview/places";
import { needsFor } from "../test/needs-kit";
import { account, clearSeams, setSeam } from "../test/fixtures";
import type { ConversationInfo } from "../lib/ipc/conversations";
import type { AccountInfo } from "../types/generated/AccountInfo";

const NOW = new Date(2026, 9, 24, 15, 0, 0).getTime();
const ACCOUNTS: AccountInfo[] = [
  account({ id: "claude-work", label: "Work Max", plan: "max-20x" }),
  account({ id: "claude-personal", label: "Personal" }),
];
const SEAMS = ["__AIJ_FIXTURE__", "__AIJ_QUOTA_DISPLAY__"];

beforeEach(() => {
  resetRailViewCache();
  setRailView(DEFAULT_VIEW);
  resetSeen();
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  clearSeams(...SEAMS);
  staleSubscriptions();
  resetRailViewCache();
});

function home(conversations: ConversationInfo[]) {
  setSeam("__AIJ_FIXTURE__", { conversations });
  needsFor({ sessions: [], conversations, accounts: ACCOUNTS, thisMac: null });
  return render(
    <ConversationsProvider>
      <HomeScreen sessions={[]} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} />
    </ConversationsProvider>,
  );
}

describe("Home's Your apps, each App with its Account's runway", () => {
  it("two Apps signed in to one Account each show its same room, named for the Account", async () => {
    setSeam("__AIJ_FIXTURE__", {
      conversations: [],
      subscriptions: [
        { key: "acct-1", tool: "claude-code", state: "signed_in", email: "o@work.com", organisation: null, reason: null, plan: "Max", renewal_date: null, fee_usd: null, differs: [],
          profiles: ["claude-work", "claude-personal"].map((id) => ({ id, label: id, folder: id, plan: "Max", renewal_date: null, fee_usd: null })) },
      ],
    });
    setSeam("__AIJ_QUOTA_DISPLAY__", [{ account: "claude-work", five_hour: { percentage: 40, state: "measured", resets_at_ms: null }, weekly: null }]);
    await loadSubscriptions(true); // the list is cached for half a minute
    const view = render(
      <ConversationsProvider>
        <HomeScreen sessions={[]} accounts={ACCOUNTS} projects={[]} now={NOW} onOpenSession={vi.fn()} onNewSession={vi.fn()} onAddAccounts={vi.fn()} />
      </ConversationsProvider>,
    );
    const card = await view.findByTestId("home-apps");
    const rows = () => within(card).getAllByTestId("home-app-cli").filter((row) => /Work Max|Personal/.test(row.textContent ?? ""));
    await waitFor(() => expect(rows().map((row) => within(row).queryByTestId("home-app-figure")?.textContent)).toEqual(["60% left", "60% left"]));
    const names = rows().map((row) => within(row).getByTestId("home-app-account").textContent);
    expect(new Set(names).size).toBe(1);
  });

  it("an App's runway sits under its status line, and its name and Go to are described by it (a11y)", async () => {
    setSeam("__AIJ_QUOTA_DISPLAY__", [{ account: "claude-work", five_hour: { percentage: 40, state: "measured", resets_at_ms: null }, weekly: null }]);
    const view = home(placesConversations(NOW));
    const card = await view.findByTestId("home-apps");
    await waitFor(() => expect(within(card).getAllByText("60% left").length).toBeGreaterThan(0));
    const row = within(card).getAllByText("60% left")[0]!.closest("li")!;
    const line = within(row).getByTestId("home-app-line");
    expect(line.compareDocumentPosition(within(row).getByTestId("home-app-runway")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const action = within(row).getAllByRole("button").find((button) => /^(Go to|Start)/.test(button.getAttribute("aria-label") ?? ""))!;
    const described = document.getElementById(action.getAttribute("aria-describedby") ?? "");
    expect(described?.textContent).toContain("60% left");
  });

});
