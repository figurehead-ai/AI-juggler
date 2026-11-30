/**
 * AJ-E3605 (D-117, Pools, calm, on 0.4.6's calm pool redesign): an ask or
 * a paused line on its node reads on the inset tone with quiet answers
 * (the node's amber word and dot say it waits: no amber box); a waiting
 * message is L2 once, its mark beside ink words, Deliver a neutral fill;
 * a node carries its level for the budget.
 */
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { CanvasEdgeInfo, NodeAskInfo } from "../../lib/ipc/pool-canvas";
import { PendingChip } from "./CanvasEdges";
import { AskLine, PausedLine, nodeLevel } from "./NodeParts";

afterEach(cleanup);

const ask: NodeAskInfo = { session_id: "s-copy", source: "message", id: "ask-1", title: "Checkout copy pass wants to message Planner", offer_always: false, at_ms: 0 };
const edge = (kind: string): CanvasEdgeInfo => ({ from_session_id: "s-plan", to_session_id: "s-cart", messages: 2, tasks: 0, last_at_ms: 0, thread_id: "t", pending: [{ message_id: "m", thread_id: "t", subject: "s", recipient: "session:s-cart", kind, ask_id: "k", at_ms: 0 }] });
const loud = /warning|danger/;

describe("AJ-E3605 — what waits on a node, calm", () => {
  it("draws an ask on the inset tone, no amber box, its first answer a neutral fill", () => {
    render(<AskLine ask={ask} />);
    const block = screen.getByTestId("node-ask");
    expect(block.className).toContain("bg-surface-2");
    expect(block.className).not.toMatch(loud);
    const first = screen.getByTestId("node-ask-once");
    expect(first.className).toContain("bg-control");
    expect(first.className).not.toMatch(loud);
  });

  it("draws a paused line the same way", () => {
    render(<PausedLine paused={{ edge: edge("hop_limit"), from: "Fix the cart totals" }} hops={5} />);
    const block = screen.getByTestId("node-paused");
    expect(block.className).not.toMatch(loud);
    expect(screen.getByTestId("edge-deliver").className).not.toMatch(loud);
  });

  it("says a waiting message once: its L2 mark beside ink words, Deliver a neutral fill", () => {
    render(<PendingChip edge={edge("waiting")} />);
    const chip = screen.getByTestId("edge-pending");
    expect(chip.dataset.level).toBe("2");
    expect(chip.className).not.toMatch(/warning|border|shadow/);
    expect(chip.querySelector(".level-mark[data-level='2']")).not.toBeNull();
    expect(chip.querySelector(".text-warning")).toBeNull();
    expect(screen.getByTestId("edge-deliver").className).toContain("bg-control");
  });

  it("gives a node its level: L3 stopped by itself, L2 while anything waits, else calm", () => {
    expect(nodeLevel({ tone: "danger" })).toBe(3);
    expect(nodeLevel({ tone: "warning" })).toBe(2);
    expect(nodeLevel(null)).toBe(0);
  });
});
