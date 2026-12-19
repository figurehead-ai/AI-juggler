/**
 * 0.5.5 J20 (S9) — a terminal not shown is let go: a session page holds
 * one terminal, its own; moving to another session lets the first one's
 * go (its scrollback with it). A tab switch keeps it mounted, hidden
 * (AJ-E1533's gate: instant, never replayed).
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { RightInspector } from "./RightInspector";
import type { InstanceInfo } from "../types/generated/InstanceInfo";

vi.mock("./TerminalView", () => ({
  TerminalView: ({ id }: { id: string; title: string }) => <div data-terminal-id={id} data-testid="instance-terminal" />,
}));

afterEach(cleanup);

const NOW = 1_800_000_000_000;

const session: InstanceInfo = {
  open: true,
  id: "sess-term", launch_recipe_id: "p", adopted: false, provider: "claude-code", account_id: "lab", account_label: "Lab", model: null, launch_model: null,
  running_model: null, model_source: "launch", status: "running", quota: null, tokens: null, cpu_pct: null, rss_bytes: null, child_count: null,
  subtask_count: null, git_branch: null, git_dirty_count: null, needs_attention: null, attention: null, started_at_ms: NOW - 41_000,
  last_activity_ms: NOW - 1_000, machine_id: "this-mac", cwd: "/Users/dev/lab/cont", kind: "terminal", isolation_label: null, project_id: null, conversation_id: null,
};

function inspector(one: InstanceInfo) {
  return (
    <RightInspector
      selection={{ kind: "instance", id: one.id }}
      data={{ instance: one, project: null, account: null, provider: null, machineId: "this-mac" }}
      sessions={[one]}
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
    />
  );
}

describe("J20 a terminal not shown is let go", () => {
  // A tab switch keeps it (AJ-E1533's gate: instant, never replayed); the
  // page moving to another session lets the first one's go.
  it("one terminal at a time: moving to another session lets the first one's go", async () => {
    const view = render(inspector(session));
    expect((await screen.findAllByTestId("instance-terminal")).map((one) => one.dataset.terminalId)).toEqual(["sess-term"]);
    view.rerender(inspector({ ...session, id: "sess-other" }));
    expect((await screen.findAllByTestId("instance-terminal")).map((one) => one.dataset.terminalId)).toEqual(["sess-other"]);
  });
});
