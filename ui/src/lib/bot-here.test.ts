/**
 * 0.5.6 (docs/design/bot-north-star.md §2): the screen shown is sent with
 * every question, its records capped at 50, and it is cleared when the
 * screen goes, never when another screen has set its own since.
 */
import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { HERE_MAX, botHere, hereRef, setBotHere, useBotHere, useBotScreen } from "./bot-here";
import type { BotHere } from "../types/generated/BotHere";

const pools = (n: number): BotHere => ({
  screen: "Pools",
  filter: null,
  about: null,
  visible: Array.from({ length: n }, (_, i) => hereRef("pool", `p${i}`, `Pool ${i}`)),
});

afterEach(() => setBotHere(null));

describe("bot-here", () => {
  it("keeps at most 50 records of a screen", () => {
    setBotHere(pools(80));
    expect(botHere()?.visible).toHaveLength(HERE_MAX);
    expect(botHere()?.visible?.[0]).toEqual({ kind: "pool", id: "p0", name: "Pool 0", at: 0 });
  });

  it("is the shown screen's while it is shown, and none after", () => {
    const { unmount } = renderHook(() => useBotHere(pools(2)));
    expect(botHere()?.screen).toBe("Pools");
    unmount();
    expect(botHere()).toBeNull();
  });

  it("never clears a place another screen set since", () => {
    const first = renderHook(() => useBotHere(pools(1)));
    renderHook(() => useBotHere({ screen: "Watches", filter: null, about: null, visible: [] }));
    first.unmount();
    expect(botHere()?.screen).toBe("Watches");
  });

  it("names the open header screen when the screen sets no place, and a screen's own place wins", () => {
    const start: { name: string | null } = { name: "Accounts" };
    const shell = renderHook(({ name }) => useBotScreen(name), { initialProps: start });
    expect(botHere()).toEqual({ screen: "Accounts", filter: null, about: null, visible: [] });
    const own = renderHook(() => useBotHere(pools(1)));
    expect(botHere()?.screen).toBe("Pools");
    own.unmount();
    shell.rerender({ name: null });
    expect(botHere()).toBeNull();
  });
});
