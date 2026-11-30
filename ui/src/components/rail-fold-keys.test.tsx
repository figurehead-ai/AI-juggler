/**
 * AJ-E3603 R2 (D-117 point 3, SEC-4): every collapsible in the rail is
 * operable from the keyboard. Enter and Space press the chevron (it is a
 * button); ← folds an open one and → unfolds a folded one, on the fold
 * itself or on its line's own way in (an App head's name). The audit of
 * 2026-11-28 found no ← → handler and no test.
 */
import { needsFor } from "../test/needs-kit";
import { cleanup, fireEvent, render, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { InstanceBoard } from "./WorkflowRail";
import { ConversationsProvider } from "../lib/conversations";
import { DEFAULT_VIEW, resetRailViewCache, setRailView } from "../lib/rail-view";
import { resetSeen } from "../lib/seen";
import { resetRailOrderCache } from "../lib/rail-order-store";
import { placesConversations } from "../preview/places";
import { foldKey, foldOf, type FoldKeyEvent } from "./rail-fold-keys";
import { project } from "../test/fixtures";

const NOW = new Date(2026, 9, 28, 10, 0, 0).getTime();
const projects = [project({ id: "proj-ai-juggler", root: "/Users/you/Dev/ai-juggler", name: "ai-juggler" })];

beforeEach(() => {
  resetRailViewCache();
  resetRailOrderCache();
  setRailView(DEFAULT_VIEW);
  resetSeen();
});
afterEach(() => {
  cleanup();
  localStorage.clear();
  Reflect.deleteProperty(window, "__AIJ_FIXTURE__");
  resetRailViewCache();
  resetRailOrderCache();
});

function board() {
  Reflect.set(window, "__AIJ_FIXTURE__", { conversations: placesConversations(NOW) });
  needsFor({ sessions: [], conversations: placesConversations(NOW), projects });
  const view = render(
    <ConversationsProvider>
      <InstanceBoard sessions={[]} loginTerminals={[]} selectedId={null} onSelect={() => {}} density="comfortable" freshness={{}} now={NOW} projects={projects} snooze={{}} onSnooze={() => {}} />
    </ConversationsProvider>,
  );
  return { view, list: view.getByTestId("rail-list") };
}

const key = (element: HTMLElement, name: "ArrowLeft" | "ArrowRight", extra: Partial<KeyboardEventInit> = {}) => {
  element.focus();
  fireEvent.keyDown(element, { key: name, ...extra });
};

describe("the rail's folds from the keyboard (AJ-E3603 R2)", () => {
  it("← folds a section head and → unfolds it; the key that has nothing to do does nothing", async () => {
    const { view } = board();
    const needs = await waitFor(() => within(view.getByTestId("rail-needs-you")).getByRole("button", { expanded: true }));
    const shown = () => view.getByTestId("rail-list").querySelectorAll("[data-rail-item]").length;
    const before = shown();
    key(needs, "ArrowRight");
    expect(needs.getAttribute("aria-expanded")).toBe("true");
    key(needs, "ArrowLeft");
    expect(needs.getAttribute("aria-expanded")).toBe("false");
    expect(shown()).toBeLessThan(before);
    key(needs, "ArrowLeft");
    expect(needs.getAttribute("aria-expanded")).toBe("false");
    key(needs, "ArrowRight");
    expect(needs.getAttribute("aria-expanded")).toBe("true");
    expect(shown()).toBe(before);
    // Open now too.
    const open = within(view.getByTestId("rail-open-now")).getByRole("button", { expanded: true });
    key(open, "ArrowLeft");
    expect(open.getAttribute("aria-expanded")).toBe("false");
    key(open, "ArrowRight");
    expect(open.getAttribute("aria-expanded")).toBe("true");
  });

  it("on an App head's name (its line's way in) the keys work its chevron; on the chevron too", async () => {
    const { list } = board();
    const head = await waitFor(() => {
      const found = Array.from(list.querySelectorAll<HTMLElement>("[data-testid='place-header']")).find((element) => within(element).queryByTestId("rail-fold"));
      expect(found).toBeTruthy();
      return found!;
    });
    const name = within(head).getByTestId("place-page");
    const chevron = within(head).getByTestId("rail-fold");
    expect(chevron.getAttribute("aria-expanded")).toBe("true");
    key(name, "ArrowLeft");
    expect(chevron.getAttribute("aria-expanded")).toBe("false");
    // Focus stays where the key was pressed.
    expect(document.activeElement).toBe(name);
    key(chevron, "ArrowRight");
    expect(within(head).getByTestId("rail-fold").getAttribute("aria-expanded")).toBe("true");
  });

  it("leaves ↑ ↓ to the list, modified arrows to the app, and a menu button alone", async () => {
    const { view, list } = board();
    const needs = await waitFor(() => within(view.getByTestId("rail-needs-you")).getByRole("button", { expanded: true }));
    key(needs, "ArrowLeft", { metaKey: true });
    expect(needs.getAttribute("aria-expanded")).toBe("true");
    key(needs, "ArrowLeft", { shiftKey: true });
    expect(needs.getAttribute("aria-expanded")).toBe("true");
    const menu = list.querySelector<HTMLElement>("button[aria-haspopup]");
    if (menu) {
      const was = menu.getAttribute("aria-expanded");
      key(menu, "ArrowRight");
      expect(menu.getAttribute("aria-expanded")).toBe(was);
      expect(document.querySelector("[role='menu']")).toBeNull();
    }
  });
});

describe("foldKey and foldOf", () => {
  function dom(html: string): HTMLElement {
    const root = document.createElement("div");
    root.innerHTML = html;
    document.body.append(root);
    return root;
  }
  afterEach(() => {
    document.body.innerHTML = "";
  });
  const event = (target: EventTarget, name: string, over: Partial<FoldKeyEvent> = {}): FoldKeyEvent => ({
    key: name,
    target,
    altKey: false,
    metaKey: false,
    ctrlKey: false,
    shiftKey: false,
    defaultPrevented: false,
    ...over,
  });

  it("acts on the line's one fold, never a nested row's, and never on a line with two", () => {
    const root = dom(`
      <div data-rail-row id="row"><button id="go">Row</button><button id="fold" aria-expanded="true">sub</button>
        <div data-rail-row id="child"><button id="child-go">Child</button><button id="child-fold" aria-expanded="false">x</button></div>
      </div>
      <div data-rail-line id="two"><button id="two-go">Two</button><button aria-expanded="true">a</button><button aria-expanded="true">b</button></div>
      <div data-rail-line><button id="none">Plain</button></div>`);
    const at = (id: string) => root.querySelector<HTMLElement>(`#${id}`)!;
    expect(foldOf(at("go"), root)).toBe(at("fold"));
    expect(foldOf(at("child-go"), root)).toBe(at("child-fold"));
    expect(foldOf(at("two-go"), root)).toBeNull();
    expect(foldOf(at("none"), root)).toBeNull();
  });

  it("never takes a key already used, a field's, or one inside what keeps its own arrows", () => {
    const root = dom(`
      <div data-rail-line><button id="fold" aria-expanded="true">a</button></div>
      <div role="radiogroup"><button id="radio" aria-expanded="true">b</button></div>
      <div data-rail-line><input id="field" /><button aria-expanded="true">c</button></div>`);
    const at = (id: string) => root.querySelector<HTMLElement>(`#${id}`)!;
    let clicks = 0;
    root.addEventListener("click", () => clicks++);
    expect(foldKey(root, event(at("fold"), "ArrowLeft", { defaultPrevented: true }))).toBe(false);
    expect(foldKey(root, event(at("radio"), "ArrowLeft"))).toBe(false);
    expect(foldKey(root, event(at("field"), "ArrowLeft"))).toBe(false);
    expect(foldKey(root, event(at("fold"), "Enter"))).toBe(false);
    expect(clicks).toBe(0);
    expect(foldKey(root, event(at("fold"), "ArrowLeft"))).toBe(true);
    expect(clicks).toBe(1);
  });
});
