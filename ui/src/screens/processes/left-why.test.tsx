/**
 * 0.5.5 J25: Processes says why a session's processes still run: its row
 * names the reason (a paused session's state says "Paused: out of usage",
 * never "Ended"), and Clean up's confirm names it and suggests by it:
 * paused, Keep them leads and Stop is quiet; orphaned, Stop leads.
 */
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ProcessGraphRowInfo } from "../../lib/ipc/processes";

vi.mock("../../lib/ipc/processes", () => ({
  processQuery: (input: object) => input,
  processesPage: vi.fn(async () => ({ items: [], next: null })),
  processesObservedVerify: vi.fn(),
  processesObservedStop: vi.fn(),
}));
vi.mock("../../lib/ipc/kill", () => ({ killVerify: vi.fn(), killExecute: vi.fn() }));

import { NameCell, StateChip } from "./cells";
import { GroupCleanupSheet } from "./GroupCleanupSheet";

afterEach(cleanup);

const RESET = Date.now() + 2 * 86_400_000;
const PAUSED = { at_ms: Date.now() - 37 * 3_600_000, window: "weekly", resets_at_ms: RESET };

function row(session: Partial<NonNullable<ProcessGraphRowInfo["session"]>>): ProcessGraphRowInfo {
  return {
    key: "s:theirs:claude-code:conv",
    kind: "session",
    depth: 1,
    parent_key: "a:desk",
    has_children: true,
    state: "ended",
    origin: "theirs",
    owner_words: "In a session in Desk App",
    cpu_pct: 0,
    rss_bytes: 800_000_000,
    ports: [47300],
    app: null,
    process: null,
    rollup: { processes: 37, rss_bytes: 800_000_000, cpu_pct: 0, ports: [47300], attention: 0, to_clean: 37, worst: "left_behind" },
    session_key: "s:theirs:claude-code:conv",
    session: {
      session_id: "conv",
      origin: "theirs",
      tool: "claude-code",
      account_id: null,
      project_id: null,
      title: "Shop checkout",
      folder_name: "shop",
      state: "ended",
      alive: false,
      root_pid: null,
      folded: false,
      shared_by: 0,
      app_itself: false,
      started_ms: null,
      ...session,
    },
  };
}

describe("Processes: why they were left behind", () => {
  it("a paused session's row names the reason and its state says Paused, never Ended", () => {
    const paused = row({ left_why: "paused", paused: PAUSED });
    const name = render(<NameCell row={paused} open={false} onToggle={() => {}} />);
    const why = name.getByTestId("process-left-why");
    expect(why.textContent).toContain("Left behind: Paused, out of usage");
    expect(why.getAttribute("title")).toMatch(/^Its account ran out .*can continue after the reset \(.+\)\. Keep these if you'll continue it\.$/);
    cleanup();
    const chip = render(<StateChip word="ended" session paused={PAUSED} />);
    const state = chip.getByTestId("process-state");
    expect(state.textContent).toBe("Paused: out of usage");
    expect(state.getAttribute("data-state")).toBe("paused");
    expect(state.getAttribute("data-level")).toBe("0");
  });

  it("a paused session whose commands are still at work says what its row and its page say", () => {
    const chip = render(<StateChip word="working_background" session paused={PAUSED} />);
    expect(chip.getByTestId("process-state").textContent).toBe("Working in background");
  });

  it("an orphaned session's row says so; one with nothing left says nothing", () => {
    const view = render(<NameCell row={row({ left_why: "orphaned" })} open={false} onToggle={() => {}} />);
    expect(view.getByTestId("process-left-why").textContent).toContain("Left behind: Orphaned");
    cleanup();
    const none = render(<NameCell row={row({})} open={false} onToggle={() => {}} />);
    expect(none.queryByTestId("process-left-why")).toBeNull();
  });

  it("Clean up's confirm names a pause and suggests keeping them", async () => {
    render(<GroupCleanupSheet session={row({ left_why: "paused", paused: PAUSED })} onClose={() => {}} />);
    const why = await screen.findByTestId("group-cleanup-why");
    expect(why.textContent).toContain("Why they still run: Paused, out of usage");
    expect(why.textContent).toContain("Keep these if you'll continue it.");
    expect(screen.getByTestId("group-cleanup-suggest").textContent).toBe("Suggested: keep them.");
    const keep = screen.getByTestId("group-cleanup-keep");
    expect(keep.hasAttribute("data-autofocus")).toBe(true);
    const stop = screen.getByTestId("group-cleanup-stop");
    expect(stop.hasAttribute("data-autofocus")).toBe(false);
    expect(stop.hasAttribute("data-danger")).toBe(false);
  });

  it("Clean up's confirm for orphans suggests cleaning them up, Stop leading", async () => {
    render(<GroupCleanupSheet session={row({ left_why: "orphaned" })} onClose={() => {}} />);
    await waitFor(() => expect(screen.getByTestId("group-cleanup-suggest").textContent).toBe("Suggested: clean them up."));
    expect(screen.getByTestId("group-cleanup-why").textContent).toContain("Their parent is gone; nothing will use them.");
    expect(screen.queryByTestId("group-cleanup-keep")).toBeNull();
    const stop = screen.getByTestId("group-cleanup-stop");
    expect(stop.hasAttribute("data-autofocus")).toBe(true);
    expect(stop.hasAttribute("data-danger")).toBe(true);
  });
});
