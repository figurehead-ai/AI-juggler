/**
 * 0.5.11 (CI a11y 6/6 on PR #313): a screen opened from a notice puts the
 * keyboard on its page (`focusPageSoon`), unless the screen put it on
 * one of its own parts as it opened (a reminder opened from its toast).
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { focusPageSoon } from "./nav";

let frames: FrameRequestCallback[] = [];
const frame = () => {
  const run = frames;
  frames = [];
  for (const callback of run) callback(0);
};

beforeEach(() => {
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => frames.push(callback));
  document.body.innerHTML = `<button id="opener">Open reminder</button><main tabindex="-1"><ul><li id="row" tabindex="-1">A reminder</li></ul><button id="old">On the page</button></main>`;
});
afterEach(() => {
  vi.unstubAllGlobals();
  document.body.innerHTML = "";
  frames = [];
});

function byId(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (!element) throw new Error(`no #${id}`);
  return element;
}

describe("the keyboard on a screen just opened", () => {
  it("lands on the page when nothing took it", () => {
    byId("opener").focus();
    focusPageSoon();
    byId("opener").remove();
    frame();
    frame();
    expect(document.activeElement?.tagName).toBe("MAIN");
  });

  it("stays on the part the screen focused as it opened, within the two frames", () => {
    byId("opener").focus();
    focusPageSoon();
    byId("opener").remove();
    frame();
    byId("row").focus();
    frame();
    expect(document.activeElement).toBe(byId("row"));
  });

  it("moves off what opened it, though that is on the page", () => {
    byId("old").focus();
    focusPageSoon();
    frame();
    frame();
    expect(document.activeElement?.tagName).toBe("MAIN");
  });
});
