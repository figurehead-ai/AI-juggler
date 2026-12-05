/**
 * 0.5.5 J20 vitest (docs/design/growing-lists.md §5.5) — a long
 * conversation mounts only the turns around its view: scrolled end to
 * end, under 200 turns are ever in the page, the turn in view always is,
 * and opening shows the newest. Counts only, no clock. jsdom has no
 * layout: each turn is 100 px and the box's geometry follows its padding.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { applySnapshot, INITIAL, TURNS_KEPT, type FeedState } from "../../lib/conversation-feed-state";
import type { TurnInfo } from "../../lib/ipc/conversations";
import { DrivenTurns } from "./DrivenPanel";

const TURN = 100;
const GAP = 20;
const VIEW = 420;

const turn = (offset: number): TurnInfo => ({
  id: `3:${offset}`,
  revision: 1,
  offset,
  open: false,
  speaker: offset % 2 ? "assistant" : "you",
  blocks: [{ kind: "text", text: `turn ${offset}`, steps: [], hidden: 0, calls: [], thoughts: [], title: null, title_running: null, after_thinking: false, message_id: null, at_ms: null, final_answer: false }],
  blocks_hidden: 0,
  at_ms: null,
  model: null,
  redacted: 0,
});

function conversation(count: number): FeedState {
  const turns = Array.from({ length: count }, (_, index) => turn(index + 1));
  return applySnapshot(INITIAL, { state: "shown", subscription: 1, generation: 3, revision: 5, layout: "stretches", turns, earlier: null, status: null, skipped: 0 });
}

const own = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetHeight")!;
beforeEach(() => {
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", {
    configurable: true,
    get(this: HTMLElement) {
      return this.dataset.turnId ? TURN : 0;
    },
  });
});
afterEach(() => {
  cleanup();
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", own);
});

/** The box's geometry from what is drawn: its padding and its turns. */
function laidOut(): { box: HTMLElement; mounted: () => HTMLElement[] } {
  const box = screen.getByTestId("driven-turns");
  const list = box.querySelector("ol")!;
  const mounted = () => [...list.querySelectorAll<HTMLElement>("[data-turn-id]")];
  let top = 0;
  const height = () => {
    const rows = mounted().length;
    return parseFloat(list.style.paddingTop || "0") + parseFloat(list.style.paddingBottom || "0") + rows * TURN + Math.max(0, rows - 1) * GAP;
  };
  Object.defineProperty(box, "clientHeight", { configurable: true, get: () => VIEW });
  Object.defineProperty(box, "scrollHeight", { configurable: true, get: height });
  Object.defineProperty(box, "scrollTop", { configurable: true, get: () => top, set: (value: number) => {
      top = Math.max(0, Math.min(value, height() - VIEW));
    } });
  box.getBoundingClientRect = () => ({ top: 0, bottom: VIEW, left: 0, right: 800, width: 800, height: VIEW, x: 0, y: 0, toJSON: () => null });
  list.getBoundingClientRect = () => ({ top: -top, bottom: height() - top, left: 0, right: 800, width: 800, height: height(), x: 0, y: -top, toJSON: () => null });
  return { box, mounted };
}

describe("J20 a long conversation, windowed", () => {
  it(`keeps under 200 of its ${TURNS_KEPT} turns mounted, scrolled from the newest to the oldest and back`, () => {
    const chat = conversation(TURNS_KEPT);
    const view = render(<DrivenTurns chat={chat} tool="claude-code" working={false} streaming={null} />);
    const { box, mounted } = laidOut();
    // Laid out now: drawn again with the geometry.
    view.rerender(<DrivenTurns chat={{ ...chat }} tool="claude-code" working={false} streaming={null} />);
    expect(mounted().length).toBeLessThan(200);
    let most = 0;
    const step = (y: number) => {
      act(() => {
        box.scrollTop = y;
        fireEvent.scroll(box);
      });
      const shown = mounted();
      most = Math.max(most, shown.length);
      expect(shown.length).toBeGreaterThan(0);
      expect(shown.length).toBeLessThan(200);
      // The whole view is covered by turns in the page: never blank.
      const list = box.querySelector("ol")!;
      const from = parseFloat(list.style.paddingTop || "0");
      const to = from + shown.length * TURN + (shown.length - 1) * GAP;
      expect(from).toBeLessThanOrEqual(box.scrollTop);
      expect(to).toBeGreaterThanOrEqual(Math.min(box.scrollTop + VIEW, box.scrollHeight - parseFloat(list.style.paddingBottom || "0")));
    };
    const end = TURNS_KEPT * (TURN + GAP);
    for (let y = end; y >= 0; y -= 1_500) step(y);
    step(0);
    for (let y = 0; y <= end; y += 1_500) step(y);
    expect(most).toBeLessThan(60);
  });
});
