/**
 * AJ-E3701 R3: Your apps, Runway by account and the feed's pinned zone
 * (Needs you now) fold, and each one's state is remembered per viewer
 * (localStorage, read and written in a try/catch): a folded section opens
 * folded on the next visit, and a viewer with no storage still folds, for
 * this visit only. The chevron is the section head's button, named with
 * its count, `aria-expanded` saying its state.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { HomeSection } from "./HomeSection";

afterEach(() => {
  cleanup();
  localStorage.clear();
  vi.restoreAllMocks();
});

const SECTIONS = [
  { id: "home-needs-now", label: "Needs you now", count: 2, level: 2 as const },
  { id: "home-apps", label: "Your apps", count: 4, level: 0 as const },
  { id: "home-runway", label: "Runway by account", count: undefined, level: 0 as const },
];

function draw(section: (typeof SECTIONS)[number]) {
  return render(
    <HomeSection id={section.id} label={section.label} count={section.count} level={section.level}>
      <p data-testid="body">what is inside</p>
    </HomeSection>,
  );
}

describe("a Home section's fold, remembered (AJ-E3701 R3)", () => {
  it.each(SECTIONS)("$label folds, stays folded on the next visit, and opens again", (section) => {
    const first = draw(section);
    const fold = screen.getByTestId(`${section.id}-fold`);
    expect(fold.getAttribute("aria-expanded")).toBe("true");
    expect(fold.getAttribute("aria-controls")).toBe(`${section.id}-body`);
    expect(screen.getByTestId("body")).toBeTruthy();
    fireEvent.click(fold);
    expect(fold.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByTestId("body")).toBeNull();
    expect(document.getElementById(`${section.id}-body`)!.hidden).toBe(true);
    expect(localStorage.getItem(`aij.home.fold.${section.id}`)).toBe("closed");

    // The next visit: folded as it was left.
    first.unmount();
    draw(section);
    const again = screen.getByTestId(`${section.id}-fold`);
    expect(again.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByTestId("body")).toBeNull();
    fireEvent.click(again);
    expect(localStorage.getItem(`aij.home.fold.${section.id}`)).toBe("open");
    cleanup();
    draw(section);
    expect(screen.getByTestId(`${section.id}-fold`).getAttribute("aria-expanded")).toBe("true");
  });

  it("keeps each section's fold apart", () => {
    draw(SECTIONS[1]!);
    fireEvent.click(screen.getByTestId("home-apps-fold"));
    cleanup();
    draw(SECTIONS[2]!);
    expect(screen.getByTestId("home-runway-fold").getAttribute("aria-expanded")).toBe("true");
  });

  it("names the chevron with its count, the pinned zone's in words with its level", () => {
    draw(SECTIONS[0]!);
    const fold = screen.getByTestId("home-needs-now-fold");
    expect(fold.getAttribute("aria-label")).toMatch(/^Needs you now 2/);
    expect(screen.getByTestId("section-count").getAttribute("data-level")).toBe("2");
    cleanup();
    draw(SECTIONS[1]!);
    expect(screen.getByTestId("home-apps-fold").getAttribute("aria-label")).toBe("Your apps 4");
  });

  it("still folds with no storage (a private window), for this visit only", () => {
    vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("no storage");
    });
    vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("no storage");
    });
    draw(SECTIONS[1]!);
    const fold = screen.getByTestId("home-apps-fold");
    expect(fold.getAttribute("aria-expanded")).toBe("true");
    fireEvent.click(fold);
    expect(fold.getAttribute("aria-expanded")).toBe("false");
  });
});
