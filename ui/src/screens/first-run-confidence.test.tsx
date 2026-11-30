/**
 * AJ-E2906 vitest — first run says where each found setup came from:
 * the row's sign-in and use in plain words (no Found, Likely or Guessed
 * badge since AJ-E1545 F18 and, in Add an app, F29); Details lists its
 * folder and where it came from, each field with its source, and the
 * scan's notes; a sign-in that may have expired says so; Look again is
 * always there and keeps the ticks on setups still found.
 */
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { FirstRun } from "./FirstRun";
import { fieldRows, rowConfidence, sourceWords } from "./first-run-confidence";
import type { DiscoveredInfo } from "../types/generated/DiscoveredInfo";
import { moreWay } from "../test/more-ways";

const w = () => window as unknown as Record<string, unknown>;
const NOW = Math.floor(Date.now() / 1000);

function setup(path: string, origin: string, inference: Partial<DiscoveredInfo["inference"]> = {}, extra: Partial<DiscoveredInfo> = {}): DiscoveredInfo {
  return {
    harness: "claude-code",
    path,
    origin,
    set_by: null,
    login: "logged_in",
    bytes: 1000,
    last_used_secs: NOW - 3600,
    managed: false,
    notes: [],
    signals: [origin],
    in_use: [],
    inference: {
      purpose: "Main",
      purpose_confidence: "found",
      purpose_rule: "usual-folder",
      login: "signed-in",
      login_confidence: "found",
      login_rule: "sign-in-present",
      activity: "active",
      activity_confidence: "found",
      activity_rule: "newest-conversation",
      activity_words: "Active this week",
      keychain_bound: false,
      ...inference,
    },
    ...extra,
  };
}

const USUAL = setup("/Users/you/.claude", "vendor-default", {}, { notes: ["Claude Code's standard location."] });
const WORK = setup("/Users/you/.claude-work", "home-pattern", { purpose: "Work", purpose_confidence: "likely", purpose_rule: "name-word" });
const ODD = setup("/Users/you/.claude-x", "env-override", { purpose: "X", purpose_confidence: "guessed", purpose_rule: "folder-name" }, { login: "logged_out", last_used_secs: NOW - 100 * 86_400 });
const STALE = setup(
  "/Users/you/.claude-old",
  "other-manager",
  { purpose: "Old", purpose_confidence: "found", purpose_rule: "usual-folder", login: "maybe-expired", login_confidence: "likely", login_rule: "sign-in-empty" },
  { login: "logged_out", set_by: "cc-switch", last_used_secs: NOW - 200 * 86_400 },
);
const report = (installs: DiscoveredInfo[]) => ({ installs, probes: [], seeds: [], desktop_apps: [], cancelled: false });

afterEach(cleanup);
beforeEach(() => {
  for (const key of Object.keys(w()).filter((key) => key.startsWith("__AIJ_"))) delete w()[key];
  w().__AIJ_SCAN_REPORT__ = report([USUAL, WORK, ODD, STALE]);
});

describe("AJ-E2906 the words", () => {
  it("the row's word is the weaker of its name and its sign-in", () => {
    expect([USUAL, WORK, ODD, STALE].map(rowConfidence)).toEqual(["found", "likely", "guessed", "likely"]);
  });

  it("says where each came from, never an internal id", () => {
    expect(sourceWords(USUAL, "Claude Code")).toBe("Claude Code's usual folder");
    expect(sourceWords(WORK, "Claude Code")).toBe("a folder named like a Claude Code setup");
    expect(sourceWords(ODD, "Claude Code")).toBe("set in your shell's settings");
    expect(sourceWords(STALE, "Claude Code")).toBe("named by cc-switch");
    expect(sourceWords({ ...STALE, set_by: null }, "Claude Code")).toBe("named by another app");
    expect(sourceWords({ ...USUAL, origin: "something-new" }, "Claude Code")).toBe("found on this computer");
  });

  it("each field has its word and source; an unknown confidence never claims more than a guess", () => {
    expect(fieldRows(STALE, { name: "claude-old", used: "Used 200 days ago" })).toEqual([
      { field: "Name", value: "claude-old", confidence: "found", source: "the tool's usual folder" },
      { field: "Sign-in", value: "May have expired", confidence: "likely", source: "its sign-in file, there but empty" },
      { field: "Last used", value: "Used 200 days ago", confidence: "found", source: "its newest conversation" },
    ]);
    const odd = { ...ODD, inference: { ...ODD.inference, purpose_confidence: "certain" } };
    expect(rowConfidence(odd)).toBe("guessed");
  });
});

describe("AJ-E2906 the found step", () => {
  // Add an app (F29, the 0.5.1 PL1 walk's F-PL1-10): plain words, as Your apps (AJ-E1545).
  const renderIt = () => render(<FirstRun mode="add" provider="claude-code" onDone={() => null} openLoginTerminal={() => null} />);
  const getFooter = () => document.querySelector<HTMLElement>("[data-testid='first-run-actions']")!;
  // A row by its folder (its tick's id carries the path; the path itself is in Details).
  const rowOf = (step: HTMLElement, folder: string) =>
    within(step).getAllByTestId("first-run-row").find((row) => row.querySelector("input")?.id.endsWith(folder.replace("~", "").trim()))!;

  it("each row says its sign-in in plain words, no Found, Likely or Guessed; renaming is said once, in the footer; an empty sign-in may have expired", async () => {
    const { findByTestId, container } = renderIt();
    const step = await findByTestId("first-run-found");
    const usual = rowOf(step, "~/.claude ");
    expect(within(step).queryAllByTestId("first-run-confidence")).toHaveLength(0);
    expect(step.textContent).not.toMatch(/Found|Likely|Guessed/);
    expect(within(usual).getByTestId("first-run-status").textContent).toContain("Signed in");
    // Where it came from is in its Details.
    fireEvent.click(within(usual).getByTestId("first-run-details-toggle"));
    expect(within(usual).getByTestId("first-run-folder").textContent).toBe("Its folder: ~/.claude · Claude Code's usual folder");
    const odd = rowOf(step, ".claude-x");
    // The 0.4 design review, 53: not on the row as well as the footer.
    expect(odd.textContent).not.toContain("rename");
    expect(container.textContent).toContain("Names and plans can be changed later.");
    // Once, at the list's foot, for every row (R4 as amended).
    expect((container.textContent ?? "").split("Names and plans can be changed later.")).toHaveLength(2);
    expect(within(getFooter()).getByText("Names and plans can be changed later.")).toBeTruthy();
    expect(rowOf(step, ".claude-old").textContent).toContain("Its sign-in may have expired");
    for (const id of ["vendor-default", "home-pattern", "env-override", "other-manager", "usual-folder", "sign-in-empty"]) expect(step.textContent).not.toContain(id);
  });

  it("Details lists each field with its source, and the scan's notes", async () => {
    const { findByTestId } = renderIt();
    const usual = rowOf(await findByTestId("first-run-found"), "~/.claude ");
    const toggle = within(usual).getByTestId("first-run-details-toggle");
    const ticked = within(usual).getByRole<HTMLInputElement>("checkbox").checked;
    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    fireEvent.click(toggle);
    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    const details = within(usual).getByTestId("first-run-details");
    expect(within(details).getAllByTestId("first-run-field").map((row) => row.textContent)).toEqual([
      "NameDefaultfrom the tool's usual folder",
      "Sign-inSigned infrom its sign-in in its folder",
      "Last usedUsed todayfrom its newest conversation",
    ]);
    expect(within(details).getByTestId("first-run-notes").textContent).toBe("Claude Code's standard location.");
    // Details never ticks or unticks the row.
    expect(within(usual).getByRole("checkbox")).toHaveProperty("checked", ticked);
  });

  it("Look again is always there and keeps the ticks on setups still found; a new one comes in as the scan suggests", async () => {
    const { findByTestId, getByTestId } = renderIt();
    const step = await findByTestId("first-run-found");
    // Add app starts with none ticked (AJ-E3514 F5): tick the odd one only.
    fireEvent.click(within(rowOf(step, ".claude-x")).getByRole("checkbox"));
    const fresh = setup("/Users/you/.claude-new", "home-pattern", { purpose_confidence: "guessed", purpose_rule: "folder-name" }, { login: "logged_out", last_used_secs: undefined });
    w().__AIJ_SCAN_REPORT__ = report([USUAL, WORK, ODD, STALE, fresh]);
    moreWay("Look again");
    await waitFor(() => expect(rowOf(getByTestId("first-run-found"), ".claude-new")).toBeTruthy());
    const again = getByTestId("first-run-found");
    expect(within(rowOf(again, "~/.claude ")).getByRole("checkbox")).toHaveProperty("checked", false);
    expect(within(rowOf(again, ".claude-x")).getByRole("checkbox")).toHaveProperty("checked", true);
    expect(within(rowOf(again, ".claude-new")).getByRole("checkbox")).toHaveProperty("checked", false);
  });
});

describe("AJ-E2906 R5 — Look again in Accounts › Add account", () => {
  const renderAdd = () => render(<FirstRun mode="add" onDone={() => null} openLoginTerminal={() => null} />);

  it("on the found step, as in first run", async () => {
    const { findByTestId, getByTestId } = renderAdd();
    await findByTestId("first-run-found");
    fireEvent.click(getByTestId("first-run-more-ways"));
    expect(getByTestId("first-run-look-again").textContent).toBe("Look again");
  });

  it("with nothing new it starts at a fresh app, still with Look again; what a new scan finds is listed", async () => {
    w().__AIJ_SCAN_REPORT__ = report([{ ...USUAL, managed: true }]);
    const { findByTestId, getByTestId, queryByTestId } = renderAdd();
    await findByTestId("first-run-fresh");
    expect(queryByTestId("first-run-found")).toBeNull();
    // Nothing new again: it stays where it is.
    fireEvent.click(getByTestId("first-run-look-again"));
    await waitFor(() => expect(getByTestId("first-run-look-again")).toBeTruthy());
    expect(queryByTestId("first-run-found")).toBeNull();
    w().__AIJ_SCAN_REPORT__ = report([{ ...USUAL, managed: true }, WORK]);
    fireEvent.click(getByTestId("first-run-look-again"));
    const found = await findByTestId("first-run-found");
    expect(found.querySelector("input[id$='.claude-work']")).not.toBeNull();
    expect(getByTestId("first-run-more-ways")).toBeTruthy();
  });
});

describe("AJ-E1545 Your apps (F18, 0.5.1 PL1 C3)", () => {
  it("no Found, Likely or Guessed word anywhere, a row's Details included", async () => {
    const { findByTestId } = render(<FirstRun mode="first-run" onDone={() => null} openLoginTerminal={() => null} />);
    const step = await findByTestId("first-run-found");
    for (const toggle of within(step).getAllByTestId("first-run-details-toggle")) fireEvent.click(toggle);
    const details = within(step).getAllByTestId("first-run-details");
    expect(details.length).toBeGreaterThan(1);
    expect(within(step).queryAllByTestId("first-run-confidence")).toHaveLength(0);
    for (const one of details) {
      for (const field of within(one).getAllByTestId("first-run-field")) expect(field.textContent).not.toMatch(/Found|Likely|Guessed/);
    }
    // Where each field came from still says it.
    expect(details.some((one) => one.textContent?.includes("from the folder's name, which reads as Work"))).toBe(true);
  });
});
