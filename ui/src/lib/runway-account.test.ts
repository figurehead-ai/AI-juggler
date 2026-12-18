/**
 * 0.5.5 J24 (the maintainer's 0.5.4 Nightly): an Account's runway read
 * "This week 0% left · Hit its limit at 7:41 PM · resets at 7:00 AM
 * tomorrow" while the Claude app's own panel said 30% used. The cause was
 * the backend's (a hit five days old outranked the newer readings of the
 * same week); here, what every screen does with what it's sent:
 * - a reading is shown only on the Account it was read under, matched by
 *   id, never by a name;
 * - a limit hit past its reset never reads as current;
 * - a hit on another day says its day, never a bare clock that reads as
 *   today's.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { previewNamed } from "../preview/names";
import { setToolsForTests } from "./tools";
import { PREVIEW_TOOLS } from "../preview/tools";
import { accountDisplay, type SubscriptionInfo } from "./subscriptions";
import { runwayOf } from "../components/AccountRunway";
import { windowView } from "./quotaWindow";
import { quotaDisplay, windowDisplay } from "./wire";

setToolsForTests(PREVIEW_TOOLS);

// Thursday 8:28 AM, as on the maintainer's report.
const NOW = new Date(2026, 11, 3, 8, 28).getTime();
const MIN = 60_000;
const HOUR = 60 * MIN;
const DAY = 24 * HOUR;

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(NOW);
});
afterEach(() => {
  vi.useRealTimers();
});

/** An Account, its id and its folders, both named "Work" (one name, two
 * Accounts: a name never picks a reading). */
const account = (key: string, folders: string[]): SubscriptionInfo => ({
  ...previewNamed([
    {
      key,
      tool: "claude-code",
      state: "signed_in",
      email: null,
      organisation: null,
      reason: null,
      profiles: folders.map((id) => ({ id, label: "Work", folder: `~/p/${id}`, plan: null, renewal_date: null, fee_usd: null })),
      plan: "Max",
      renewal_date: null,
      fee_usd: null,
      differs: [],
      choices: [],
    },
  ])[0]!,
  display_name: "Work",
  account_id: `acct:anthropic:${key}`,
});

const weekly = (used: number, measuredAt: number, extra: Parameters<typeof windowDisplay>[1] = {}) =>
  windowDisplay("tracking", { percentage: used, badge: "measured", measured_at_ms: measuredAt, resets_at_ms: NOW + DAY - 88 * MIN, reset_basis: "measured", ...extra });

describe("a reading is the Account's it was read under", () => {
  it("account A's reading never shows on account B's card, though both are on one folder and one name", () => {
    const a = account("a", ["shared"]);
    const b = account("b", ["shared"]);
    // The folder's display read under A (its CLI's sign-in), and one read
    // under B (a Claude app profile on its own sign-in, D-135).
    const underA = quotaDisplay("shared", { signed_in_as: "acct:anthropic:a", weekly: weekly(100, NOW - 5 * DAY, { state: "exhausted", source: "api_retry" }) });
    const underB = quotaDisplay("shared", { signed_in_as: "acct:anthropic:b", weekly: weekly(30, NOW - 7 * MIN, { source: "usage_cache", source_words: "Claude Code's last usage check" }) });
    expect(accountDisplay(b, [underA, underB])).toBe(underB);
    expect(accountDisplay(a, [underA, underB])).toBe(underA);
    // With only A's reading there, B's card has none, never A's.
    expect(accountDisplay(b, [underA])).toBeUndefined();
    expect(runwayOf(accountDisplay(b, [underA])).left).toBeNull();
  });
});

describe("a limit hit", () => {
  it("past its reset never reads as current", () => {
    const view = windowView(weekly(100, NOW - 6 * DAY, { state: "exhausted", source: "api_retry", resets_at_ms: NOW - HOUR }));
    expect(view.left).toBeNull();
    expect(view.tone).toBe("none");
    expect(view.words).not.toMatch(/Hit its limit|Used up/);
    expect(view.words).toMatch(/that window has reset since$/);
  });

  it("on another day says its day; today's says its time", () => {
    const resets = new Date(2026, 11, 4, 7, 0).getTime();
    const saturday = new Date(2026, 10, 28, 19, 41).getTime();
    const old = windowView(weekly(100, saturday, { state: "exhausted", source: "api_retry", resets_at_ms: resets }));
    const day = new Date(saturday).toLocaleDateString([], { weekday: "short" });
    const clock = new Date(saturday).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
    expect(old.words).toBe(`Hit its limit ${day} ${clock} · resets at ${new Date(resets).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" })} tomorrow`);
    // Ten minutes ago, but never before today's midnight (just after
    // midnight, ten minutes ago is yesterday).
    const hitToday = Math.max(NOW - 10 * MIN, new Date(NOW).setHours(0, 0, 0, 0));
    const today = windowView(weekly(100, hitToday, { state: "exhausted", source: "api_retry", resets_at_ms: resets }));
    expect(today.words).toMatch(/^Hit its limit at \d/);
  });
});
