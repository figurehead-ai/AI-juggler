/**
 * AJ-E2810 R8 and AJ-E2811 R8: the Subagents tree from the keyboard (↓
 * moves, ← and → fold and unfold, ↩ opens a subagent's page), and a tool with no
 * way to stop one subagent says what stops them all, with no Stop button.
 */
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as ipc from "../../lib/ipc/subagents";
import { forgetPaged } from "../../lib/paged";
import { SubagentsTab } from "./SubagentsTab";
import { NOW, TREE, agent, detailOf, listed, model, section } from "./subagents.test-kit";

afterEach(() => {
  cleanup();
  forgetPaged();
  vi.restoreAllMocks();
});

const focused = () => document.activeElement?.getAttribute("data-row-index");

describe("the Subagents tree from the keyboard (AJ-E2810 R8)", () => {
  it("↓ moves from its heading to the subagent under it, and ↩ opens that subagent's page", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    const read = vi.spyOn(ipc, "subagentsDetail").mockImplementation((_, __, id) => Promise.resolve(detailOf(agent(id))));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    await screen.findAllByTestId("subagent-row");
    const tree = screen.getByRole("treegrid");
    const first = tree.querySelector<HTMLElement>('[data-row-index="1"]')!;
    act(() => first.focus());
    fireEvent.keyDown(first, { key: "ArrowDown" });
    await waitFor(() => expect(focused()).toBe("2"));
    fireEvent.keyDown(document.activeElement!, { key: "Enter" });
    await waitFor(() => expect(read).toHaveBeenCalledWith("work", "c1", "a1"));
  });
});

describe("folding from the keyboard (AJ-E2810 R8)", () => {
  it("← on a day asks for it folded and → for it open (the backend draws the rows)", async () => {
    // As the backend answers: a day asked folded comes back folded.
    const day = "day:2026-10-21";
    const list = vi
      .spyOn(ipc, "subagentsList")
      .mockImplementation((_, __, ___, query) => Promise.resolve(query?.closed.includes(day) ? listed([...TREE.slice(0, 3), section(day, 2, { open: false }), TREE[6]!], { summary: listed(TREE).summary }) : listed(TREE)));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    await screen.findAllByTestId("subagent-row");
    // The root, Working now, its one, Finished, then today.
    const at = () => screen.getByRole("treegrid").querySelector<HTMLElement>('[data-row-index="4"]')!;
    const asked = () => list.mock.calls.at(-1)?.[3];
    act(() => at().focus());
    fireEvent.keyDown(at(), { key: "ArrowLeft" });
    await waitFor(() => expect(asked()?.closed).toContain(day));
    await waitFor(() => expect(at().getAttribute("aria-expanded")).toBe("false"));
    fireEvent.keyDown(at(), { key: "ArrowRight" });
    await waitFor(() => expect(asked()?.open).toContain(day));
  });
});

describe("Stop, when the tool has no way to stop one (AJ-E2811 R8)", () => {
  it("says stopping the session stops them all, and offers no Stop button", async () => {
    vi.spyOn(ipc, "subagentsList").mockResolvedValue(listed(TREE));
    vi.spyOn(ipc, "subagentsDetail").mockResolvedValue(detailOf(agent("a1", { status: "running", ended_ms: null })));
    render(<SubagentsTab model={model} title="Fix the cart totals" visible now={NOW} />);
    fireEvent.click((await screen.findAllByTestId("subagent-row"))[0]!);
    const stop = await screen.findByTestId("subagent-stop-box");
    expect(stop.textContent).toContain("AI Juggler can't stop one subagent inside a Kit Tool session it doesn't drive. Stopping the session stops all of them.");
    expect(stop.querySelector("button")).toBeNull();
    // It ran no commands: no "Stop it" link where nothing was started.
    expect(screen.getByTestId("subagent-processes-box").textContent).toContain("It ran no commands, so it started no processes.");
    expect(screen.queryByTestId("subagent-processes-tab")).toBeNull();
  });
});
