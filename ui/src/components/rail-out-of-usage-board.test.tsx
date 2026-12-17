/**
 * 0.5.10 (the maintainer: an App out of usage is seen at a glance in the
 * left navigation) — the rail by App, with the Work Max Account out of
 * usage and Personal with room, read from the Account's readings as every
 * Out mark is: the Work Max Apps, one Desktop (Claude app · Work Max) and
 * one CLI (Claude Code · Work Max), wear the quiet red tint on their
 * header and on each of their session rows; Claude app · Personal and
 * ChatGPT, and every Needs you row, don't. The gallery's out-of-usage
 * state (places-gallery) draws this same world.
 */
import { needsFor } from "../test/needs-kit";
import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { InstanceBoard } from "./WorkflowRail";
import { ConversationsProvider } from "../lib/conversations";
import { DEFAULT_VIEW, resetRailViewCache, setRailView } from "../lib/rail-view";
import { resetSeen } from "../lib/seen";
import { resetRailOrderCache } from "../lib/rail-order-store";
import { placesConversations } from "../preview/places";
import type { ProjectInfo } from "../types/generated/ProjectInfo";

const NOW = new Date(2026, 9, 24, 15, 0, 0).getTime();
/** The preview's seams: the world it reads, and the Accounts' readings. */
const seam = (name: "__AIJ_FIXTURE__" | "__AIJ_QUOTA_DISPLAY__", value?: unknown) => (value === undefined ? Reflect.deleteProperty(window, name) : Reflect.set(window, name, value));

const ACCOUNTS = [
  { id: "claude-work", provider: "claude-code", label: "Work Max", plan: "max-20x", login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
  { id: "claude-personal", provider: "claude-code", label: "Personal", plan: null, login_state: "logged_in", cleanup_opt_in: false, renewal_date: null, preview_opt_in: false, in_place: false },
];
const project = (id: string, name: string): ProjectInfo => ({ id, root: `/Users/you/Dev/${name}`, name, last_activity_ms: null, active_instance: null, accounts_used: [], instance_count: 0, history_sessions: 0, history_last_used_ms: null, repo: null, missing: false });
const projects = [project("proj-ai-juggler", "ai-juggler"), project("proj-payments", "payments-api")];

/** A five-hour reading `used` % through, resetting in 2 h. */
const reading = (account: string, used: number) => ({
  account,
  five_hour: { state: used >= 100 ? "exhausted" : "tracking", percentage: used, resets_at_ms: NOW + 2 * 3_600_000, reset_basis: "measured", measured_at_ms: NOW - 60_000, badge: "measured", burned_tokens: 0 },
  weekly: null,
  renewal: { state: "none", label: "", entered_by_user: false },
  forecast: { state: "learning", tte_min: null, range_min: null, range_max: null, badge: "measured" },
  unavailable_reason: null,
  credits: null,
});

beforeEach(() => {
  // The Out mark reads the clock (a reset passed is room again): the world's.
  vi.useFakeTimers({ now: NOW, toFake: ["Date"] });
  resetRailViewCache();
  resetRailOrderCache();
  setRailView(DEFAULT_VIEW);
  resetSeen();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  localStorage.clear();
  seam("__AIJ_FIXTURE__");
  seam("__AIJ_QUOTA_DISPLAY__");
  resetRailViewCache();
  resetRailOrderCache();
});

function board(readings: unknown[]) {
  const conversations = placesConversations(NOW);
  seam("__AIJ_FIXTURE__", { accounts: ACCOUNTS, projects, sessions: [], conversations });
  seam("__AIJ_QUOTA_DISPLAY__", readings);
  needsFor({ sessions: [], conversations, projects });
  return render(
    <ConversationsProvider>
      <InstanceBoard sessions={[]} loginTerminals={[]} selectedId={null} onSelect={() => {}} density="comfortable" freshness={{}} now={NOW} projects={projects} snooze={{}} onSnooze={() => {}} />
    </ConversationsProvider>,
  );
}

/** The App headers by their App key, each with whether it is tinted. */
function headers(root: HTMLElement): Record<string, boolean> {
  return Object.fromEntries([...root.querySelectorAll<HTMLElement>("[data-testid='place-header']")].map((head) => [head.dataset.place ?? "", head.dataset.outOfUsage === "true"]));
}

/** Open now's rows (not Needs you's) by conversation id, each with whether it is tinted. */
function rows(root: HTMLElement): Record<string, boolean> {
  const open = [...root.querySelectorAll<HTMLElement>("[data-rail-row]")].filter((row) => row.closest("[data-rail-line]") && !row.querySelector("[data-testid='need-word']"));
  return Object.fromEntries(open.flatMap((row) => {
    const id = row.querySelector<HTMLElement>("[data-conversation-id]")?.dataset.conversationId;
    return id ? [[id, row.dataset.outOfUsage === "true"]] : [];
  }));
}

describe("0.5.10 an App out of usage in the rail", () => {
  it("tints a Desktop and a CLI App on the out Account, and their session rows; Apps with room stay as they were", async () => {
    const view = board([reading("claude-work", 100), reading("claude-personal", 40)]);
    const root = await view.findByTestId("place-board");
    await waitFor(() => expect(Object.values(headers(root)).filter(Boolean)).toHaveLength(2));
    const heads = headers(root);
    const tinted = Object.keys(heads).filter((key) => heads[key]);
    // One Desktop App and one CLI App, both on Work Max.
    expect(tinted.sort()).toEqual(["app|claude-app|Work", "cli|claude-code|claude-work"]);
    expect(Object.keys(heads).filter((key) => !heads[key]).sort()).toEqual(["app|claude-app|Personal", "app|codex-app|"]);
    // Its words in the tint, never the danger word; the Out mark stays beside them.
    const desktop = root.querySelector<HTMLElement>(`[data-testid='place-header'][data-place='${tinted.find((key) => key.startsWith("app|"))}']`)!;
    expect(desktop.querySelector("[data-testid='place-profile']")!.className).toContain("text-out-of-usage");
    expect(desktop.querySelector("[data-testid='place-app-word']")!.className).toContain("text-out-of-usage-muted");
    expect(desktop.querySelector("[data-testid='place-room']")?.getAttribute("data-kind")).toBe("out");
    // Rows: Work Max's (desktop outside-1, CLI outside-6) tinted; Personal's and ChatGPT's not.
    const drawn = rows(root);
    expect(drawn).toMatchObject({ "outside-1": true, "outside-6": true, "outside-4": false, "outside-10": false });
    const row = root.querySelector<HTMLElement>("[data-rail-row][data-out-of-usage='true'] [data-testid='row-title']")!;
    expect(row.className).toContain("text-out-of-usage");
    expect(row.className).not.toContain("text-danger");
    // Needs you's rows are not its App's rows: never tinted.
    const needs = [...root.querySelectorAll<HTMLElement>("[data-rail-row]")].filter((one) => one.querySelector("[data-testid='need-word']"));
    expect(needs.every((one) => one.dataset.outOfUsage === undefined)).toBe(true);
  });

  it("with room on every Account (or low), nothing is tinted", async () => {
    const view = board([reading("claude-work", 85), reading("claude-personal", 40)]);
    const root = await view.findByTestId("place-board");
    await act(async () => {
      await new Promise((done) => setTimeout(done, 50));
    });
    expect(Object.values(headers(root)).some(Boolean)).toBe(false);
    expect(root.querySelectorAll("[data-out-of-usage='true']")).toHaveLength(0);
  });
});
