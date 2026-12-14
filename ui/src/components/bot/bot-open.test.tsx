/**
 * AJ-E3874 (the dead Open chip, 0.5.8): "Which account has the most
 * usage left?" offered "Open <account>", and the page it opened was
 * empty: the row's id is its folder's, the Accounts page is keyed by the
 * Account. Open goes by the Account's key, and nothing offers Open for a
 * row with no page.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { R } from "../../preview/bot";
import type { BotRowInfo } from "../../types/generated/BotRowInfo";
import type { BotTurnInfo } from "../../types/generated/BotTurnInfo";
import { BotActions } from "./BotStatus";
import { BotNavContext, opens, type BotNav } from "./bot-nav";

afterEach(cleanup);

function answered(row: BotRowInfo): BotTurnInfo {
  return {
    id: "t-room", cursor: "t-room", at_ms: 0, question: "Which account has the most usage left?", lang: "en", outcome: "answered", scope: null, rows: [row], total: 1, tallies: [], unknown: null, shortcut: null,
    looked: { reach: "everything", scope: null, memories: 0 }, written: { parts: [{ text: "“Work” has the most room (as of 12 hours ago): 46% of its weekly window is left, 54% used.", cites: [1] }], model_name: "On this Mac", on_this_mac: true }, memory: null, used: [], live: true, redacted: false, flagged: false,
  };
}

function mount(row: BotRowInfo) {
  const openRow = vi.fn();
  const nav: BotNav = { openRow, goTo: null, openShortcut: () => undefined, openSettings: () => undefined, openPlace: () => undefined };
  render(
    <BotNavContext.Provider value={nav}>
      <BotActions turn={answered(row)} latest said={false} />
    </BotNavContext.Provider>,
  );
  return openRow;
}

describe("AJ-E3874: Open goes where the page is", () => {
  it("an Account signed in to a known Account opens it by that Account's key", () => {
    const row = { ...R.work, account_key: "acct:anthropic:0123456789abcdef" };
    const openRow = mount(row);
    fireEvent.click(screen.getByTestId("bot-action-open"));
    expect(openRow).toHaveBeenCalledWith(row);
  });

  it("an Account with no Account to open offers no Open, never a dead page", () => {
    mount({ ...R.work, account_key: null });
    expect(screen.queryByTestId("bot-action-open")).toBeNull();
  });

  it("each kind opens only with a page to open", () => {
    expect(opens({ ...R.work, account_key: "acct:anthropic:1" })).toBe(true);
    expect(opens({ ...R.work, account_key: null })).toBe(false);
    expect(opens(R.taskDone)).toBe(true);
    expect(opens({ ...R.taskDone, pool_id: null })).toBe(false);
    expect(opens(R.loginDone)).toBe(true);
    expect(opens({ ...R.loginDone, gone: true })).toBe(false);
  });
});

describe("AJ-E3875: an Account names the apps it's signed in through", () => {
  it("several apps or profiles are named under it; one isn't", async () => {
    const { rowPlace } = await import("../../lib/bot-words");
    expect(rowPlace({ ...R.work, folder_names: ["Work Max", "Claude app · Work"] })).toBe("Account · this week · through Work Max, Claude app · Work");
    expect(rowPlace(R.work)).toBe("Account · this week");
  });
});
