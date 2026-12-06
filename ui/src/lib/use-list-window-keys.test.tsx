/**
 * 0.5.6 finding 6: This Mac's Ports view crashed (React #185) when two
 * rows shared a key (a dual-stack listener) and the first row is a pixel
 * shorter (`first:border-t-0`): one key took 55 and 56 in turn and the
 * measuring never settled. A key is measured once a pass, so no list can
 * loop on a caller's duplicate.
 */
import { cleanup, render } from "@testing-library/react";
import { useRef, type JSX } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useListWindow } from "./use-list-window";

function Rows({ keys }: { keys: string[] }): JSX.Element {
  const box = useRef<HTMLDivElement | null>(null);
  const list = useRef<HTMLDivElement | null>(null);
  const win = useListWindow({ keys, estimate: () => 50, edge: "top", box, own: true, list });
  return (
    <div ref={box} style={{ overflowY: "auto", height: 400 }}>
      <div ref={list}>
        {keys.slice(win.from, win.to).map((key, i) => (
          <div key={`${key}-${i}`} data-row-key={key}>
            {key}
          </div>
        ))}
      </div>
    </div>
  );
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("useListWindow measuring", () => {
  it("settles when two rows share a key and the first row is shorter", () => {
    vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockImplementation(function (this: HTMLElement) {
      if (!this.hasAttribute("data-row-key")) return 400;
      return this.previousElementSibling === null ? 55 : 56;
    });
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const { container } = render(<Rows keys={["5000-797", "5000-797", "7000-801"]} />);
    expect(container.querySelectorAll("[data-row-key]")).toHaveLength(3);
    expect(warn).toHaveBeenCalledWith("list window: two rows share the key 5000-797");
  });
});
