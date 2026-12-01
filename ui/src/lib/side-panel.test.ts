/**
 * AJ-E2114 — one side-column state per page type: hidden or shown
 * (remembered, a blocked store meaning the default), narrow (the room
 * decides, never remembered), floated until dismissed, and present only
 * while a page draws it (so the toggles show only then).
 */
import { afterEach, describe, expect, it, vi } from "vitest";
import { dismissSide, forgetSide, revealSide, setSideNarrow, sideInView, sidePresent, toggleSide, useSide } from "./side-panel";
import { renderHook, act } from "@testing-library/react";
import { matches } from "./shortcuts";

afterEach(() => {
  forgetSide();
  localStorage.clear();
});

const at = (page: "session" | "home" | "pool") => renderHook(() => useSide(page)).result;

describe("AJ-E2114 the side column's state", () => {
  it("wide: the toggle hides and shows it, remembered per page type", () => {
    const leave = sidePresent("session");
    const session = at("session");
    expect(session.current).toMatchObject({ hidden: false, shown: true, collapsed: false, present: 1 });
    act(() => toggleSide("session"));
    expect(session.current).toMatchObject({ hidden: true, shown: false, collapsed: true });
    expect(localStorage.getItem("aij.side.session")).toBe("hidden");
    // Another page type keeps its own choice.
    expect(at("home").current.hidden).toBe(false);
    forgetSide();
    expect(at("session").current.hidden).toBe(true);
    act(() => toggleSide("session"));
    expect(localStorage.getItem("aij.side.session")).toBe("shown");
    leave();
  });

  it("narrow: the toggle floats it and dismisses it, never remembered; a change of room dismisses it", () => {
    sidePresent("home");
    const home = at("home");
    act(() => setSideNarrow("home", true));
    expect(home.current).toMatchObject({ narrow: true, open: false, shown: false, collapsed: true });
    act(() => toggleSide("home"));
    expect(home.current).toMatchObject({ open: true, shown: true });
    expect(localStorage.getItem("aij.side.home")).toBeNull();
    act(() => dismissSide("home"));
    expect(home.current.open).toBe(false);
    act(() => toggleSide("home"));
    act(() => setSideNarrow("home", false));
    expect(home.current).toMatchObject({ narrow: false, open: false, shown: true, collapsed: false });
  });

  it("a choice the column shows floats it on a narrow page only; a hidden column stays hidden", () => {
    sidePresent("pool");
    const pool = at("pool");
    act(() => revealSide("pool"));
    expect(pool.current.open).toBe(false);
    act(() => setSideNarrow("pool", true));
    act(() => revealSide("pool"));
    expect(pool.current.open).toBe(true);
  });

  it("present only while a page draws it; ⌥⌘B goes to the page drawn", () => {
    expect(sideInView()).toBeNull();
    const leave = sidePresent("pool");
    expect(sideInView()).toBe("pool");
    leave();
    expect(sideInView()).toBeNull();
    expect(at("pool").current.present).toBe(0);
  });

  it("⌥⌘B is the shortcut, by the key's place (⌥ changes what the key reads)", () => {
    expect(matches("side-panel", { key: "∫", code: "KeyB", metaKey: true, altKey: true, ctrlKey: false, shiftKey: false })).toBe(true);
    expect(matches("side-panel", { key: "b", code: "KeyB", metaKey: true, altKey: false, ctrlKey: false, shiftKey: false })).toBe(false);
    expect(matches("toggle-rail", { key: "∫", code: "KeyB", metaKey: true, altKey: true, ctrlKey: false, shiftKey: false })).toBe(false);
  });

  it("a blocked store means the default, shown", () => {
    const blocked = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    expect(at("session").current.hidden).toBe(false);
    blocked.mockRestore();
  });
});
