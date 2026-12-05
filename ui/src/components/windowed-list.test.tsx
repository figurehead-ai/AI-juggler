/**
 * 0.5.5 J20 vitest (docs/design/growing-lists.md §5.5) — the shared
 * windowed list mounts only the rows around its view: 5,000 rows scrolled
 * from end to end never have 200 in the page, the view is always covered,
 * and a focused row scrolled far away stays mounted and focused. Counts
 * only, no clock. jsdom has no layout: each row is 40 px and the box's
 * geometry follows its padding.
 */
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { PagedList as Paged } from "../lib/paged";
import { WindowedList } from "./WindowedList";

const ROW = 40;
const VIEW = 600;
const COUNT = 5_000;

const own = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetHeight")!;
beforeEach(() => {
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", {
    configurable: true,
    get(this: HTMLElement) {
      return this.dataset.rowKey ? ROW : 0;
    },
  });
});
afterEach(() => {
  cleanup();
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", own);
});

const rows = Array.from({ length: COUNT }, (_, index) => `row-${index}`);
const list: Paged<string> = { items: rows, total: COUNT, loading: false, stale: false, loadingMore: false, hasMore: false, error: null, loadMore: () => {}, refresh: () => {} };

function draw() {
  return <WindowedList list={list} keyOf={(row) => row} rowHeight={ROW} maxHeight={VIEW} label="Rows" empty={null} renderRow={(row) => <button type="button">{row}</button>} testId="rows" />;
}

function laidOut() {
  const box = screen.getByTestId("rows");
  const ul = box.querySelector("ul")!;
  const mounted = () => [...ul.querySelectorAll<HTMLElement>("li[data-row-key]")];
  let top = 0;
  const height = () => parseFloat(ul.style.paddingTop || "0") + parseFloat(ul.style.paddingBottom || "0") + mounted().length * ROW;
  Object.defineProperty(box, "clientHeight", { configurable: true, get: () => VIEW });
  Object.defineProperty(box, "scrollHeight", { configurable: true, get: height });
  Object.defineProperty(box, "scrollTop", { configurable: true, get: () => top, set: (value: number) => {
      top = Math.max(0, Math.min(value, height() - VIEW));
    } });
  box.getBoundingClientRect = () => ({ top: 0, bottom: VIEW, left: 0, right: 800, width: 800, height: VIEW, x: 0, y: 0, toJSON: () => null });
  ul.getBoundingClientRect = () => ({ top: -top, bottom: height() - top, left: 0, right: 800, width: 800, height: height(), x: 0, y: -top, toJSON: () => null });
  return { box, ul, mounted };
}

describe("J20 the shared windowed list", () => {
  it(`keeps under 200 of ${COUNT} rows mounted from end to end, the view always covered`, () => {
    const view = render(draw());
    const { box, ul, mounted } = laidOut();
    view.rerender(draw());
    let most = 0;
    const step = (y: number) => {
      act(() => {
        box.scrollTop = y;
        fireEvent.scroll(box);
      });
      const shown = mounted();
      most = Math.max(most, shown.length);
      expect(shown.length).toBeLessThan(200);
      const from = parseFloat(ul.style.paddingTop || "0");
      expect(from).toBeLessThanOrEqual(box.scrollTop);
      expect(from + shown.length * ROW).toBeGreaterThanOrEqual(box.scrollTop + VIEW);
      // Its place in the whole list, for a screen reader.
      expect(shown[0]!.getAttribute("aria-setsize")).toBe(String(COUNT));
    };
    for (let y = 0; y <= COUNT * ROW; y += 7_000) step(y);
    step(COUNT * ROW);
    for (let y = COUNT * ROW; y >= 0; y -= 7_000) step(y);
    expect(most).toBeLessThan(80);
  });

  it("a focused row scrolled far away stays mounted and focused; ↓ goes on from it", () => {
    const view = render(draw());
    const { box, mounted } = laidOut();
    view.rerender(draw());
    const first = screen.getByText("row-0");
    act(() => first.focus());
    act(() => {
      box.scrollTop = 2_000 * ROW;
      fireEvent.scroll(box);
    });
    expect(mounted().length).toBeLessThan(200);
    expect(document.activeElement?.textContent).toBe("row-0");
    act(() => {
      fireEvent.keyDown(document.activeElement!, { key: "ArrowDown" });
    });
    expect(document.activeElement?.textContent).toBe("row-1");
  });
});
