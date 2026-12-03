/**
 * 0.5.5 J20 (S9) — a terminal not shown is let go: the session page's
 * terminal (its Overview tab) is mounted while that tab shows, and gone
 * while another tab does (its scrollback with it); back on Overview, it
 * mounts again (and replays the session's output ring as it opens).
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { RightInspector } from "./RightInspector";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

vi.mock("./TerminalView", () => ({
  TerminalView: ({ id }: { id: string; title: string }) => <div data-terminal-id={id} data-testid="instance-terminal" />,
}));

afterEach(cleanup);

const NOW = 1_800_000_000_000;

const session: InstanceInfo = {
  id: "sess-term", launch_recipe_id: "p", adopted: false, provider: "claude-code", account_id: "lab", account_label: "Lab", model: null, launch_model: null,
  running_model: null, model_source: "launch", status: "running", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
  subtask_count: null, git_branch: null, git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: NOW - 41_000,
  last_activity_ms: NOW - 1_000, machine_id: "this-mac", cwd: "/Users/dev/lab/cont", kind: "terminal", isolation_label: null, project_id: null, conversation_id: null,
};

describe("J20 a terminal not shown is let go", () => {
  it("is mounted on Overview only, and mounted again when Overview shows again", async () => {
    render(
      <RightInspector
        selection={{ kind: "instance", id: session.id }}
        data={{ instance: session, project: null, account: null, provider: null, machineId: "this-mac" }}
        sessions={[session]}
        projects={[]}
        accounts={[]}
        profiles={[]}
        terminalTitle="Lab · session"
        freshness={{}}
        now={NOW}
        onOpenProject={() => {}}
        onOpenSession={() => {}}
        onLaunch={() => {}}
        onStopped={() => {}}
        onHandover={() => {}}
        onNew={() => {}}
      />,
    );
    expect(await screen.findAllByTestId("instance-terminal")).toHaveLength(1);
    const tabs = screen.getAllByRole("tab");
    const other = tabs.find((tab) => tab.getAttribute("aria-selected") !== "true")!;
    fireEvent.click(other);
    expect(screen.queryAllByTestId("instance-terminal")).toHaveLength(0);
    fireEvent.click(tabs.find((tab) => tab !== other && /overview/i.test(tab.textContent ?? ""))!);
    expect(await screen.findAllByTestId("instance-terminal")).toHaveLength(1);
  });
});
