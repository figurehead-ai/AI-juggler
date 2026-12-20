import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RightInspector } from "./RightInspector";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { served } from "../test/fixtures";

/**
 * AJ-E409 evidence: the Quality/Performance tab — every signal labelled
 * with its tier, exact honesty copy, no composite score anywhere, and
 * the View-as-table text alternative.
 */

const NOW = 1_728_800_000_000;

// Hoisted: vi.mock factories run before module scope initializes, so
// the fixtures the factory closes over must live inside vi.hoisted.
const { qualityMock } = vi.hoisted(() => {
  const NOW = 1_728_800_000_000;
  const qualityFixtures: Record<string, import("../types/generated/QualitySignalsInfo").QualitySignalsInfo> = {
    full: {
      tokens_bars: [420, 510, 380, 600, 540],
      avg_tokens_per_min: 490,
      error_label: "2 errors / 41 turns",
      errors_not_measurable: false,
      context_used: null,
      context_window: null,
      cumulative: { input: 12_345, output: 6_789, cache_read: 0, cache_write: 0, reasoning: 0 },
      session_cost_usd: 0.69,
      priced_model: "opus",
      quota_forecast: "Not using its limit right now",
      stuck: { rule: "stuck_no_output", inputs: ["no output 6m", "cpu 0.3%"], since_ms: NOW - 6 * 60_000 },
      stuck_episodes: 1,
      end_context: null,
    },
    ended: {
      tokens_bars: [0, 0, 0, 0, 0],
      avg_tokens_per_min: 0,
      error_label: "2 errors / 41 turns",
      errors_not_measurable: false,
      context_used: null,
      context_window: null,
      cumulative: { input: 900, output: 300, cache_read: 0, cache_write: 0, reasoning: 0 },
      session_cost_usd: null,
      priced_model: null,
      quota_forecast: "Not using its limit right now",
      stuck: null,
      stuck_episodes: 2,
      end_context: [142_000, 200_000],
    },
    idle: {
      tokens_bars: [0, 0, 0, 0, 0],
      avg_tokens_per_min: 0,
      error_label: "Not measurable (interactive)",
      errors_not_measurable: true,
      context_used: null,
      context_window: null,
      cumulative: { input: 0, output: 0, cache_read: 0, cache_write: 0, reasoning: 0 },
      session_cost_usd: null,
      priced_model: null,
      quota_forecast: "Not using its limit right now",
      stuck: null,
      stuck_episodes: 0,
      end_context: null,
    },
  };
  return {
    qualityMock: vi.fn(
      async (id: string): Promise<import("../types/generated/QualitySignalsInfo").QualitySignalsInfo | null> =>
        qualityFixtures[id] ?? null,
    ),
  };
});
vi.mock("../lib/ipc/instances", async (importOriginal) => {
  const original = await importOriginal<typeof import("../lib/ipc/instances")>();
  return { ...original, instanceQuality: qualityMock };
});
vi.mock("./TerminalView", () => ({
  TerminalView: ({ id }: { id: string; title: string }) => <div data-terminal-id={id} />,
}));



function instance(id: string, overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id,
    launch_recipe_id: "p-1",
    adopted: false,
    provider: "claude-code",
    account_id: "a1",
    account_label: "Work Max",
    model: "opus",
    launch_model: "opus",
    running_model: null,
    model_source: "opus" === null ? "unknown" : "launch",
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

const base = {
  projects: [] as ProjectInfo[],
  accounts: [{ id: "a1", provider: "claude-code", label: "Work Max", plan: null, login_state: "logged_in" }] as AccountInfo[],
  profiles: [] as LaunchRecipeInfo[],
  terminalTitle: null,
  freshness: {},
  now: NOW,
  onOpenProject: () => {},
  onOpenSession: () => {},
  onLaunch: async () => {},
  onStopped: () => {},
  onHandover: () => {},
  onNew: () => {},
};

function qualityShell(row: InstanceInfo) {
  const view = render(
    <RightInspector
      selection={{ kind: "instance", id: row.id }}
      data={{ instance: row, project: null, account: null, provider: null, machineId: "this-mac" }}
      sessions={[row]}
      {...base}
    />,
  );
  fireEvent.click(view.container.querySelector("#page-tab-usage")!);
  return view;
}

afterEach(cleanup);
beforeEach(() => qualityMock.mockClear());

describe("AJ-E409 Quality tab signals (D-07)", () => {
  it("renders every signal with its tier tag and exact copy", async () => {
    const { container } = qualityShell(instance("full"));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-tokens"]')).not.toBeNull());
    expect(container.querySelector('[data-testid="quality-tokens"]')!.textContent).toContain("490 a minute on average over the last 5 minutes");
    // The tier in plain words under each reading, never a boxed tag.
    expect(container.querySelector('[data-testid="quality-tokens"]')!.textContent).not.toContain("Measured");
    // 0.0.11 walk, Q5: each tier tag says what it means, beside it.
    expect(container.querySelector('[data-testid="quality-tokens"] [data-testid="tier-words"]')!.textContent).toBe("read from the session");
    expect(container.querySelector('[data-testid="quality-cost"] [data-testid="tier-words"]')!.textContent).toBe("a best guess");
    expect(container.querySelector('[data-testid="quality-stuck"] [data-testid="tier-words"]')!.textContent).toBe("worked out from what's measured");
    // No engine words on the screen.
    expect(container.querySelector('[data-testid="quality-tab"]')!.textContent).not.toMatch(/idle is a real 0|value-equiv|RSS|stuck_no_output|not burning/);
    expect(container.querySelector('[data-testid="quality-errors"]')!.textContent).toContain("2 errors / 41 turns");
    expect(container.querySelector('[data-testid="quality-context"]')!.textContent).toContain(
      "Claude Code doesn't say how full its context is",
    );
    expect(container.querySelector('[data-testid="quality-context"]')!.textContent).toContain("tokens in and out in this session so far");
    expect(container.querySelector('[data-testid="quality-cost"]')!.textContent).toContain("what the API would charge, not your bill");
    expect(container.querySelector('[data-testid="quality-cost"]')!.textContent).not.toContain("'s API prices");
    // A plain dollar sign, no backslash before it (0.0.11 walk).
    expect(container.querySelector('[data-testid="quality-cost"]')!.textContent).toMatch(/~\$\d+\.\d{2}/);
    expect(container.querySelector('[data-testid="quality-cost"]')!.textContent).toMatch(/for Opus/i);
    expect(container.querySelector('[data-testid="quality-forecast"]')!.textContent).toContain("Not using its limit right now");
    expect(container.querySelector('[data-testid="quality-stuck"]')!.textContent).toContain("Probably stuck");
    expect(container.querySelector('[data-testid="quality-stuck"]')!.textContent).toContain("no output 6m");
    expect(container.querySelector('[data-testid="quality-stuck"]')!.textContent).toContain("No output for a while");
  });

  it("idle 0 tok/min renders as a real zero — distinct from no data", async () => {
    const { container } = qualityShell(instance("idle"));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-tokens"]')).not.toBeNull());
    expect(container.querySelector('[data-testid="quality-tokens"]')!.textContent).toContain("0 a minute on average over the last 5 minutes");
    expect(container.querySelector('[data-testid="quality-errors"]')!.textContent).toContain(
      "Can't be counted in an interactive session",
    );
    expect(container.querySelector('[data-testid="quality-cost"]')!.textContent).toContain("No price known for this model, so no cost is shown");
  });

  it("AJ-E2903: an ended session shows its context at finish and how often it got stuck", async () => {
    const { container } = qualityShell(instance("ended", { status: "finished" }));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-context-end"]')).not.toBeNull());
    expect(container.querySelector('[data-testid="quality-context-end"]')!.textContent).toContain("71% (142,000 / 200,000)");
    expect(container.querySelector('[data-testid="quality-stuck-episodes"]')!.textContent).toContain("2 times, from the states AI Juggler recorded");
    cleanup();
    const live = qualityShell(instance("full"));
    await waitFor(() => expect(live.container.querySelector('[data-testid="quality-errors"]')).not.toBeNull());
    expect(live.container.querySelector('[data-testid="quality-context-end"]')).toBeNull();
  });

  it("no transcript at all renders the `no data` state", async () => {
    const { container } = qualityShell(instance("unknown"));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-tab"]')).not.toBeNull());
    expect(container.textContent).toContain("Nothing measured yet — this fills in as the session works.");
  });

  it("View as table swaps the chart for a text alternative (a11y)", async () => {
    const { container } = qualityShell(instance("full"));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-tokens"]')).not.toBeNull());
    // Scoped: the inspector now renders other aria-pressed toggles
    // (AJ-E209 ranked switch rows) above this tab's own toggle.
    const toggle = Array.from(
      container.querySelectorAll<HTMLButtonElement>("button[aria-pressed]"),
    ).find((button) => button.textContent?.includes("View as table"))!;
    expect(toggle.textContent).toContain("View as table");
    fireEvent.click(toggle);
    const table = container.querySelector('[data-testid="quality-tokens"] table');
    expect(table).not.toBeNull();
    expect(table!.textContent).toContain("600");
    expect(toggle.getAttribute("aria-pressed")).toBe("true");
  });

  it("no composite score exists in the UI (grep gate, component level)", async () => {
    const { container } = qualityShell(instance("full"));
    await waitFor(() => expect(container.querySelector('[data-testid="quality-tokens"]')).not.toBeNull());
    const text = (container.textContent ?? "").toLowerCase();
    for (const banned of ["quality score", "health score", "/100", "score:"]) {
      expect(text).not.toContain(banned);
    }
  });
});
