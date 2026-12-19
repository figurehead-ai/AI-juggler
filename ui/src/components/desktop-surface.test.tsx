import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RightInspector } from "./RightInspector";
import type { AccountInfo } from "../types/generated/AccountInfo";
import type { FocusOutcomeInfo } from "../types/generated/FocusOutcomeInfo";
import type { InstanceInfo } from "../types/generated/InstanceInfo";
import type { LaunchRecipeInfo } from "../types/generated/LaunchRecipeInfo";
import type { ProjectInfo } from "../types/generated/ProjectInfo";
import { served } from "../test/fixtures";

/**
 * AJ-E413 evidence (desktop Instance surface, Req.3): the desktop
 * surface replaces the terminal card — status/account/project/
 * resources with `Open / Focus window` primary, the per-Provider
 * isolation claim verbatim (single-account warning), focus outcome
 * text after the attempt, no hand-over section — while terminal
 * Instances keep the terminal card and hand-over (regression guard).
 */

vi.mock("./TerminalView", () => ({
  TerminalView: ({ id }: { id: string; title: string }) => (
    <div data-terminal-id={id} data-testid="instance-terminal" />
  ),
}));

afterEach(cleanup);
beforeEach(() => {
  localStorage.clear();
  focus.calls.length = 0;
});

// AJ-E413 seam (E410 pattern): the focus source is injected, so the
// statically-imported bridge never needs mocking.
const FOCUSED: FocusOutcomeInfo = {
  outcome: "Focused window",
  permission_missing: false,
  window_title: "notes-a",
};
const focus = {
  calls: [] as string[],
  next: FOCUSED as FocusOutcomeInfo,
  bridge: async (id: string) => {
    focus.calls.push(id);
    return focus.next;
  },
};

const NOW = 1_728_800_000_000;
const LABEL = "Single-account app — Juggler tracks, cannot isolate";

function mk(overrides: Partial<InstanceInfo> = {}): InstanceInfo {
  return served({
    id: "sess-desktop-1",
    launch_recipe_id: "p-3",
    adopted: false,
    provider: "fake-desktop",
    account_id: "fake-desk",
    account_label: "Fake Desk",
    model: null,
    launch_model: null,
    running_model: null,
    model_source: "unknown",
    status: "running",
    quota: null,
    tokens: null,
    cpu_pct: 2.4,
    rss_bytes: 88_000_000,
    child_count: 1,
    subtask_count: null,
    git_branch: null,
    git_dirty_count: null,
    needs_attention: null,
    attention: null,
    started_at_ms: NOW - 42 * 60_000,
    last_activity_ms: NOW - 5_000,
    machine_id: "this-mac",
    cwd: "/Users/dev/sacrificial",
    kind: "desktop",
    isolation_label: LABEL,
    project_id: "proj-3",
    conversation_id: null,
    ...overrides,
  });
}

const project: ProjectInfo = {
  id: "proj-3", root: "/Users/dev/sacrificial", name: "sacrificial", last_activity_ms: null,
  active_instance: null, accounts_used: ["Fake Desk"], instance_count: 1, history_sessions: 0, history_last_used_ms: null, repo: null,
  missing: false,
};
const account: AccountInfo = {
  id: "fake-desk", provider: "fake-desktop", label: "Fake Desk", plan: null, login_state: "logged_in", cleanup_opt_in: false,
  renewal_date: null,
  preview_opt_in: false, in_place: false,
};
const recipe: LaunchRecipeInfo = {
  id: "p-3", name: "App", account_id: "fake-desk", account_label: "Fake Desk",
  provider: "fake-desktop", model: null, default_cwd: null, restart_on_crash: null,
};

function shell(instance: InstanceInfo) {
  return render(
    <RightInspector
      selection={{ kind: "instance", id: instance.id }}
      data={{
        instance,
        project,
        account,
        provider: null,
        machineId: "this-mac",
      }}
      sessions={[instance]}
      projects={[project]}
      accounts={[account]}
      profiles={[recipe]}
      terminalTitle="Fake Desk · instance"
      freshness={{}}
      now={NOW}
      onOpenProject={() => {}}
      onOpenSession={() => {}}
      onLaunch={async () => {}}
      onStopped={() => {}}
      onHandover={() => {}}
      onNew={() => {}}
      focusBridge={focus.bridge}
    />,
  );
}

describe("AJ-E413 desktop Instance surface (Req.3)", () => {
  it("renders the surface with focus primary, honest resources, and NO terminal card", () => {
    const { container } = shell(mk());
    const surface = container.querySelector('[data-testid="desktop-surface"]')!;
    expect(surface).not.toBeNull();
    // Focus is the primary action; the terminal card is not rendered.
    const focus = surface.querySelector('[data-testid="desktop-focus"]') as HTMLButtonElement;
    expect(focus).not.toBeNull();
    expect(focus.textContent).toContain("Open / Focus window");
    // 0.5.1 critique: the page's one filled button is its head's Go to it.
    expect(focus.hasAttribute("data-primary")).toBe(false);
    expect(container.querySelector('[data-testid="instance-terminal"]')).toBeNull();
    // Status, account, project, resources — measured values, verbatim.
    expect(surface.textContent).toContain("Working");
    expect(surface.textContent).toContain("fake-desktop");
    expect(surface.textContent).toContain("Fake Desk · sacrificial");
    expect(surface.textContent).toContain("84 MB"); // 88e6 bytes, 1024-based
    expect(surface.textContent).toContain("No usage recorded yet");
  });

  it("0.5.1 F70: says what a one-account app means in plain words, with no amber behind them", () => {
    const { container } = shell(mk());
    const note = container.querySelector<HTMLElement>('[data-testid="desktop-isolation"]')!;
    expect(note.textContent).toBe("One account at a time: AI Juggler can't open a second copy of this app, so one session at a time with it.");
    expect(note.textContent).not.toContain(LABEL);
    expect(note.outerHTML).not.toMatch(/warning/);
  });

  it("hides the isolation callout when the provider has no label (null, never guessed)", () => {
    const { container } = shell(mk({ isolation_label: null }));
    expect(container.querySelector('[data-testid="desktop-isolation"]')).toBeNull();
  });

  it("focus click calls the bridge and reports the outcome tier verbatim", async () => {
    focus.next = { outcome: "Focused window", permission_missing: false, window_title: "notes-a" };
    const { container } = shell(mk());
    fireEvent.click(container.querySelector('[data-testid="desktop-focus"]')!);
    await vi.waitFor(() =>
      expect(container.querySelector('[data-testid="desktop-focus-outcome"]')?.textContent)
        .toContain("Focused window"),
    );
    expect(container.querySelector('[data-testid="desktop-focus-outcome"]')?.textContent)
      .toContain("notes-a");
    expect(focus.calls).toEqual(["sess-desktop-1"]);
  });

  it("missing permission shows the one-time dismissible explainer (AJ-E414 Req.3)", async () => {
    localStorage.removeItem("aij.a11y-explainer.dismissed");
    focus.next = { outcome: "App opened — window not found", permission_missing: true, window_title: null };
    const { container } = shell(mk());
    fireEvent.click(container.querySelector('[data-testid="desktop-focus"]')!);
    const explainer = await vi.waitFor(() => {
      const node = container.querySelector('[data-testid="desktop-a11y-explainer"]');
      expect(node).not.toBeNull();
      return node!;
    });
    // 0.5.1 F70: plain words, an amber mark (no amber card), and its
    // action a secondary: the header's Go to it is the one filled button.
    expect(explainer.textContent).toContain(
      "AI Juggler opened the app, but bringing this session's own window forward needs Accessibility permission for AI Juggler.",
    );
    expect(explainer.textContent).not.toMatch(/(^|[^I] )Juggler/);
    expect(explainer.getAttribute("data-level")).toBe("needs-you");
    expect(explainer.className).not.toMatch(/bg-warning/);
    expect(explainer.querySelector('[data-testid="open-a11y-settings"]')?.hasAttribute("data-primary")).toBe(false);
    // Copy-exact explainer + a deep-link button; dismissal persists and
    // the next degraded attempt stays quiet.
    expect(explainer.querySelector('[data-testid="open-a11y-settings"]')).not.toBeNull();
    fireEvent.click(explainer.querySelector("button:not([data-testid])")!);
    expect(localStorage.getItem("aij.a11y-explainer.dismissed")).toBe("1");
    await vi.waitFor(() =>
      expect(container.querySelector('[data-testid="desktop-a11y-explainer"]')).toBeNull(),
    );
    fireEvent.click(container.querySelector('[data-testid="desktop-focus"]')!);
    await vi.waitFor(() =>
      expect(container.querySelector('[data-testid="desktop-focus-outcome"]')?.textContent)
        .toContain("App opened — window not found"),
    );
    expect(container.querySelector('[data-testid="desktop-a11y-explainer"]')).toBeNull();
  });

  it("an earlier dismissal keeps the explainer hidden across mounts", async () => {
    localStorage.setItem("aij.a11y-explainer.dismissed", "1");
    focus.next = { outcome: "App opened — window not found", permission_missing: true, window_title: null };
    const { container } = shell(mk());
    fireEvent.click(container.querySelector('[data-testid="desktop-focus"]')!);
    await vi.waitFor(() =>
      expect(container.querySelector('[data-testid="desktop-focus-outcome"]')).not.toBeNull(),
    );
    expect(container.querySelector('[data-testid="desktop-a11y-explainer"]')).toBeNull();
  });

  it("no hand-over section on a desktop Instance (there is no terminal context to move)", () => {
    const { container } = shell(mk());
    expect(container.querySelector('[data-testid="handover-section"]')).toBeNull();
  });

  it("exited and crashed states read as app states, not terminal states", () => {
    const exited = shell(mk({ status: "finished" }));
    expect(exited.container.textContent).toContain("The app exited.");
    expect(exited.getByTestId("header-relaunch").textContent).toBe("Relaunch");
    expect(exited.container.textContent).not.toContain("scrollback replayed");
    cleanup();
    const crashed = shell(mk({ status: "failed" }));
    expect(crashed.container.textContent).toContain("The app crashed; its exit details are on the Processes tab.");
    expect(crashed.container.textContent).not.toContain("scrollback replayed");
  });

  it("0.5.1 F81: ended, it offers only what works and says once why it can't resume", () => {
    for (const status of ["failed", "finished"] as const) {
      const view = shell(mk({ status, cpu_pct: null, rss_bytes: null, child_count: 0 }));
      const surface = view.getByTestId("desktop-surface");
      // No Open / Focus window for an app that isn't running, no empty
      // resources, no second copy of the header's state.
      expect(view.queryByTestId("desktop-focus")).toBeNull();
      expect(view.queryByTestId("desktop-resources")).toBeNull();
      expect(surface.textContent).not.toContain("cpu —");
      expect(surface.textContent).not.toContain("No usage recorded yet");
      expect(surface.textContent).not.toContain("Stopped with an error");
      // Its tool can't resume (D-127: hidden, never a greyed filled
      // button): Relaunch is the way on, the one filled button, and the
      // panel says why once.
      expect(view.queryByTestId("header-resume")).toBeNull();
      expect(view.container.textContent).not.toContain("Can't resume here");
      expect(view.getByTestId("header-relaunch").hasAttribute("data-primary")).toBe(true);
      expect(view.getByTestId("desktop-state-line").textContent).toContain("fake-desktop can't resume a conversation from AI Juggler");
      expect(view.getByTestId("desktop-state-line").textContent).toContain("Relaunch");
      cleanup();
    }
  });

  it("0.5.1 F81: running, it keeps Open / Focus window and its resources", () => {
    const view = shell(mk());
    expect(view.getByTestId("desktop-focus")).toBeTruthy();
    expect(view.getByTestId("desktop-resources")).toBeTruthy();
  });

  it("its page's body is the Window preview (labelled honestly, not 'Terminal'), and opens it", () => {
    const { container } = shell(mk());
    expect(container.querySelector("#page-tab-window")?.textContent).toBe("Window preview");
    expect(container.querySelector("#page-tab-terminal")).toBeNull();
    fireEvent.click(container.querySelector('[data-testid="desktop-focus"]')!);
    expect(focus.calls).toEqual(["sess-desktop-1"]);
  });

  it("terminal Instances keep the terminal card and hand-over (regression guard)", async () => {
    const { container } = shell(
      mk({
        id: "sess-2",
        kind: "terminal",
        provider: "claude-code",
        isolation_label: null,
        model: "opus",
        model_source: "launch",
      }),
    );
    // The terminal's code loads on first use (lib/lazy).
    await waitFor(() => expect(container.querySelector('[data-testid="instance-terminal"]')).not.toBeNull());
    expect(container.querySelector('[data-testid="desktop-surface"]')).toBeNull();
    expect(container.querySelector('[data-testid="handover-section"]')).not.toBeNull();
  });
});
