/**
 * 0.5.8 (the maintainer's ruling: "Every App is going to be connected to an
 * account, so we can just show apps and include the accounts in the app"):
 * Home's Your apps rows carry their Account's runway; "Runway by account"
 * is gone. Each state, as a row draws it: measured (the thin bar, "31%
 * left · resets …"), Low, Out (the one Out chip, its level by the work on
 * it), an old reading ("as of 2 days ago"), an estimate ("About 15% left
 * (estimated)", never Out), not measured ("Limits not measured yet" and
 * the one Measure control), a tool without limits (its reason), no Account
 * known ("Sign-in not known yet", never "Account unknown"), not signed in,
 * and two Apps on one Account (each the same room, each on its own).
 */
import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AppRunway, appRunway, appRunwayWords, SIGN_IN_NOT_KNOWN, type AppRunwayReads, type AppRunwayView } from "./HomeAppRunway";
import { forecastDisplay, quotaDisplay, windowDisplay } from "../lib/wire";
import { resetsWords, whenWords } from "../lib/time-words";
import { SIGN_IN_FOLDER } from "../lib/sign-in-folder";
import { detailOf, instance } from "../test/fixtures";
import type { QuotaDisplayData, WindowDisplay } from "../lib/ipc/quota";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { SubscriptionInfo } from "../lib/subscriptions";

const draws = vi.hoisted(() => ({ row: 0 }));
vi.mock("./Avatar", async (original) => {
  const real = await original<typeof import("./Avatar")>();
  return {
    ...real,
    AccountAvatar: (props: Parameters<typeof real.AccountAvatar>[0]) => {
      draws.row += 1;
      return real.AccountAvatar(props);
    },
  };
});

const NOW = new Date(2026, 11, 6, 19, 0).getTime();
const HOUR = 3_600_000;
const DAY = 24 * HOUR;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(NOW);
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  Reflect.deleteProperty(window, "__AIJ_PROBE__");
});

const folder = (id: string, label: string, over: Partial<AccountInfo> = {}): AccountInfo => ({
  id, provider: "claude-code", label, plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false, ...over,
});
const display = (account: string, used: number, resetsAtMs: number | null = null, over: Partial<QuotaDisplayData> = {}): QuotaDisplayData => ({
  ...quotaDisplay(account),
  five_hour: windowDisplay(used >= 100 ? "exhausted" : "tracking", { percentage: used, resets_at_ms: resetsAtMs }),
  weekly: null,
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: forecastDisplay("learning", { badge: "" }),
  ...over,
});
const account = (key: string, name: string, over: Partial<SubscriptionInfo> = {}): SubscriptionInfo => ({
  key, account_id: `acct:${key}`, name: null, display_name: name, colour_slot: 1, tool: "claude-code", state: "signed_in", email: null, organisation: null, reason: null,
  profiles: [], plan: null, renewal_date: null, fee_usd: null, differs: [], choices: [], ...over,
});
const profile = (id: string) => ({ id, label: id, folder: `~/${id}`, plan: null, renewal_date: null, fee_usd: null });
const reads = (over: Partial<AppRunwayReads>): AppRunwayReads => ({ accounts: [], subscriptions: null, quota: [], quotaKnown: true, sessions: [], ...over });

function draw(view: AppRunwayView) {
  render(<AppRunway view={view} id="runway" />);
  return screen.getByTestId("home-app-runway");
}

describe("measured: the thin bar and one line", () => {
  it("says the Account, the room and when it resets: '60% left · resets at 9:00 PM'", () => {
    const resets = NOW + 2 * HOUR;
    const view = appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work")], subscriptions: [account("w", "Work Max", { profiles: [profile("work")], apps: ["cli:work"] })], quota: [display("work", 40, resets)] }), NOW);
    const row = draw(view);
    expect(within(row).getByTestId("home-app-account").textContent).toBe("Work Max");
    expect(within(row).getByTestId("home-app-figure").textContent).toBe("60% left");
    expect(within(row).getByTestId("home-app-fact").textContent).toBe(resetsWords(resets, NOW));
    expect(within(row).getByTestId("home-app-runway-meter").firstElementChild!.getAttribute("data-state")).toBe("healthy");
    expect(appRunwayWords(view)).toBe(`On Work Max: 60% left · ${resetsWords(resets, NOW)}`);
  });

  it("at 25 % or less says Low; amber only while a live session works on it at 10 % or less (D-117)", () => {
    const quiet = draw(appRunway("cli:side", "side", reads({ accounts: [folder("side", "Side")], quota: [display("side", 85)] }), NOW));
    const figure = within(quiet).getByTestId("home-app-figure");
    expect(figure.textContent).toBe("Low · 15% left");
    expect(figure.className).not.toContain("text-warning");
    expect(within(quiet).getByTestId("home-app-runway-meter").firstElementChild!.getAttribute("data-state")).toBe("low");
    cleanup();
    const live = [instance({ account_id: "work", status: "running" })];
    const busy = draw(appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work")], quota: [display("work", 92)], sessions: live }), NOW));
    expect(within(busy).getByTestId("home-app-figure").className).toContain("text-warning");
  });

  it("an old reading says how old: 'as of 2 days ago'", () => {
    const week: WindowDisplay = windowDisplay("stale", { percentage: 66, badge: "measured", measured_at_ms: NOW - 2 * DAY, resets_at_ms: NOW + 4 * DAY, reset_basis: "measured" });
    const row = draw(appRunway("cli:lab", "lab", reads({ accounts: [folder("lab", "Lab")], quota: [quotaDisplay("lab", { weekly: week })] }), NOW));
    expect(within(row).getByTestId("home-app-figure").textContent).toBe("34% left");
    expect(within(row).getAllByTestId("home-app-fact").map((fact) => fact.textContent)).toEqual([resetsWords(NOW + 4 * DAY, NOW), "as of 2 days ago"]);
  });

  it("an estimate since an old reading says About … (estimated), never Out, its bar not the red one (D-181)", () => {
    const week: WindowDisplay = windowDisplay("stale", { percentage: 71, projected_pct: 100, badge: "measured", measured_at_ms: NOW - DAY, resets_at_ms: NOW + 4 * DAY, reset_basis: "measured", source: "desktop_app", source_words: "the Claude app" });
    const view = appRunway("cli:max", "max", reads({ accounts: [folder("max", "Max")], quota: [quotaDisplay("max", { weekly: week })] }), NOW);
    const row = draw(view);
    expect(within(row).getByTestId("home-app-figure").textContent).toBe("About 0% left (estimated)");
    expect(within(row).queryByTestId("home-app-out")).toBeNull();
    expect(within(row).getByTestId("home-app-runway-meter").firstElementChild!.getAttribute("data-state")).toBe("low");
    // The old reading is in its tooltip.
    expect(within(row).getByTitle(/last reading 29% left, from the Claude app, 1 day ago/)).toBeTruthy();
  });
});

describe("Out: the fact line says Out, under a full red bar (0.5.8: no pill)", () => {
  it("says 'Out · resets …' in place of 0% left; a quiet note (L1) with nothing running, the red chip (L3) under live work (H35)", () => {
    const resets = NOW + 12 * HOUR;
    const at = (sessions = [] as ReturnType<typeof instance>[]) => appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work")], quota: [display("work", 100, resets)], sessions }), NOW);
    const row = draw(at());
    const chip = within(row).getByTestId("home-app-out");
    const spaced = (text: string | null) => (text ?? "").replace(/\s/g, " ");
    expect(spaced(chip.textContent)).toContain(spaced(`Out · resets ${whenWords(resets, NOW)}`));
    expect(chip.dataset.level).toBe("1");
    expect(chip.className).not.toMatch(/text-danger|danger-soft/);
    // 0.5.8: the fact line in words, no pill and no glyph.
    expect(chip.className).not.toMatch(/rounded|border/);
    expect(within(row).getByTestId("home-app-runway-meter").firstElementChild!.getAttribute("data-state")).toBe("out");
    expect(within(row).queryByText("0% left", { exact: false })).toBeNull();
    cleanup();
    const loud = within(draw(at([instance({ account_id: "work", status: "running" })]))).getByTestId("home-app-out");
    expect(loud.dataset.level).toBe("3");
    expect(loud.className).toContain("text-danger");
  });
});

describe("not measured: one plain line, no bar", () => {
  it("says 'Limits not measured yet' with the one Measure control (How it's measured › where the tool has no check)", async () => {
    const row = draw(appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work")], quota: [] }), NOW));
    expect(row.textContent).toContain("Limits not measured yet");
    expect(within(row).queryByTestId("home-app-runway-meter")).toBeNull();
    expect(await within(row).findByRole("button", { name: /^How it's measured/ })).toBeTruthy();
  });

  it("a tool that doesn't report its limits says so, with nothing to measure", () => {
    const reason = "Grok Build doesn't report its limits to AI Juggler yet";
    const row = draw(appRunway("cli:grok", "grok", reads({ accounts: [folder("grok", "Grok", { provider: "grok" })], quota: [display("grok", 0, null, { unavailable_reason: reason, five_hour: null })] }), NOW));
    expect(row.textContent).toContain(reason);
    expect(row.textContent).not.toMatch(/% left|Measure|How it's measured/);
  });

  it("before the first reading, a track holds the row's height", () => {
    render(<AppRunway view={appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work")], quotaKnown: false }), NOW)} id="r" />);
    expect(screen.getByTestId("home-app-runway-pending")).toBeTruthy();
  });

  it("an Account only desktop apps use (no CLI folder) is read without a crash (the 0.5.0 re-walk, R1)", () => {
    const only = account("p", "Personal", { apps: ["app:claude:personal"] });
    const row = draw(appRunway("app:claude:personal", null, reads({ subscriptions: [only] }), NOW));
    expect(row.textContent).toContain("Personal");
    expect(row.textContent).toContain("Limits not measured yet");
  });
});

describe("no Account known: never 'Account unknown'", () => {
  it("a desktop App the list puts on no Account yet: Sign-in not known yet", () => {
    const other = account("w", "Work", { apps: ["cli:work"], profiles: [profile("work")] });
    const row = draw(appRunway("app:claude:new", null, reads({ subscriptions: [other] }), NOW));
    expect(row.textContent).toBe(SIGN_IN_NOT_KNOWN);
  });

  it("a CLI App whose sign-in can't be read: Sign-in not known yet, with Sign in again ›", () => {
    const heard: unknown[] = [];
    const listen = (event: Event) => heard.push(detailOf(event));
    window.addEventListener(SIGN_IN_FOLDER, listen);
    const unknown = account("u", "Account unknown", { account_id: null, state: "unverified", reason: "its sign-in can't be read", tool: "grok", profiles: [profile("grok")] });
    const row = draw(appRunway("cli:grok", "grok", reads({ accounts: [folder("grok", "Grok")], subscriptions: [unknown] }), NOW));
    expect(row.textContent).toContain(SIGN_IN_NOT_KNOWN);
    expect(row.textContent).not.toContain("Account unknown");
    fireEvent.click(within(row).getByRole("button", { name: /^Sign in again/ }));
    expect(heard).toEqual([{ id: "grok", label: "Grok" }]);
    window.removeEventListener(SIGN_IN_FOLDER, listen);
  });

  it("a CLI App not signed in: Not signed in, with Sign in ›", () => {
    const row = draw(appRunway("cli:work", "work", reads({ accounts: [folder("work", "Work", { login_state: "logged_out" })] }), NOW));
    expect(row.textContent).toContain("Not signed in");
    expect(within(row).getByRole("button", { name: /^Sign in/ })).toBeTruthy();
  });
});

describe("two Apps on one Account", () => {
  it("each shows the Account's same room, on its own", () => {
    const shared = account("w", "Work Max", { profiles: [profile("work")], apps: ["cli:work", "app:claude:work"] });
    const all = reads({ accounts: [folder("work", "Work")], subscriptions: [shared], quota: [display("work", 30)] });
    const cli = appRunway("cli:work", "work", all, NOW);
    const desktop = appRunway("app:claude:work", null, all, NOW);
    expect(desktop).toEqual(cli);
    expect(appRunwayWords(desktop)).toBe("On Work Max: 70% left");
  });
});

describe("AJ-E805 R3: a row's runway draws again only when what it shows changed", () => {
  it("equal answers draw nothing again; a changed reading draws it", () => {
    const at = (used: number) => <AppRunway view={appRunway("cli:a1", "a1", reads({ accounts: [folder("a1", "Work")], quota: [display("a1", used)] }), NOW)} id="r" />;
    draws.row = 0;
    const view = render(at(10));
    expect(draws.row).toBe(1);
    for (let i = 0; i < 5; i++) act(() => view.rerender(at(10)));
    expect(draws.row).toBe(1);
    act(() => view.rerender(at(30)));
    expect(draws.row).toBe(2);
    expect(screen.getByTestId("home-app-figure").textContent).toBe("70% left");
  });
});
