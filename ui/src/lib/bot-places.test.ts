/**
 * AJ-E3872 R4 — the places a Bot answer names become links by id: a
 * Settings path as far as Settings has it, a guide page or section only
 * when the guide has it, never a dead link, and the words unchanged.
 */
import { describe, expect, it } from "vitest";
import { placeKey, placePieces, type PlacePiece } from "./bot-places";
import { targetOf } from "../screens/settings/panes";
import { GUIDE_PAGES } from "../types/generated/guidePages";

const links = (pieces: PlacePiece[]) => pieces.filter((piece) => piece.target).map((piece) => [piece.text, placeKey(piece.target!)]);
const words = (pieces: PlacePiece[]) => pieces.map((piece) => piece.text).join("");

describe("Settings paths", () => {
  it("a pane and its section open where Settings' own links land", () => {
    const text = "Turn it off in Settings › Accounts › Usage readings, or see Settings › Desktop apps.";
    const pieces = placePieces(text);
    expect(words(pieces)).toBe(text);
    expect(links(pieces)).toEqual([
      ["Settings › Accounts › Usage readings", "settings:usage-readings"],
      ["Settings › Desktop apps", "settings:desktop-apps"],
    ]);
    // Each key is one Settings itself opens (D-25's links, `targetOf`).
    expect(targetOf("usage-readings")).toEqual({ pane: "accounts", anchor: "usage-readings" });
    expect(targetOf("desktop-apps")).toEqual({ pane: "desktop-apps" });
  });

  it("a path is linked as far as Settings has it; the rest stays words", () => {
    const pieces = placePieces("Choose Settings › Accounts › Add an app.");
    expect(links(pieces)).toEqual([["Settings › Accounts", "settings:accounts"]]);
    expect(words(pieces)).toBe("Choose Settings › Accounts › Add an app.");
  });

  it("a group opens its first pane, or the pane named under it", () => {
    expect(links(placePieces("Settings › AI › Models › Bot reports"))).toEqual([["Settings › AI › Models › Bot reports", "settings:bot-reports"]]);
    expect(links(placePieces("Pick one in Settings › AI."))).toEqual([["Settings › AI", "settings:ai-models"]]);
    expect(links(placePieces("Settings > Notifications"))).toEqual([["Settings > Notifications", "settings:notifications"]]);
  });

  it("unknown places, System Settings and plain mentions stay words", () => {
    for (const text of [
      "Open System Settings › Privacy & Security.",
      "macOS Settings › General",
      "Settings › Nowhere › Else",
      "Your settings are kept.",
      "Open Settings to change it.",
    ]) {
      const pieces = placePieces(text);
      expect(links(pieces), text).toEqual([]);
      expect(words(pieces)).toBe(text);
    }
  });
});

describe("guide pages", () => {
  const accounts = GUIDE_PAGES.find((page) => page.id === "accounts")!;

  it("a quoted title, with a section after it, opens that page at that section", () => {
    const text = `From the guide's “${accounts.title}” › Add an app: choose Add an app on the Accounts page.`;
    const pieces = placePieces(text);
    expect(words(pieces)).toBe(text);
    expect(links(pieces)).toEqual([[`“${accounts.title}” › Add an app`, "guide:accounts#add-an-app"]]);
  });

  it("the guide's page by name, and a quoted heading found on one page only", () => {
    expect(links(placePieces("The guide's Switch account page says how."))).toEqual([["Switch account", "guide:switching"]]);
    expect(links(placePieces("See “Add an app” in the guide."))).toEqual([["“Add an app”", "guide:accounts#add-an-app"]]);
  });

  it("a guide name is linked only in an answer that speaks of the guide", () => {
    expect(links(placePieces(`Open “${accounts.title}” from the rail.`))).toEqual([]);
    // One sentence of an answer whose other sentence names the guide.
    expect(links(placePieces(`See “${accounts.title}”.`, `The guide explains it. See “${accounts.title}”.`))).toHaveLength(1);
  });

  it("a page the guide doesn't have stays words", () => {
    expect(links(placePieces("The guide's “Flying cars” page."))).toEqual([]);
  });

  it("every page and every section the list names opens by an id the guide route takes", () => {
    for (const page of GUIDE_PAGES) {
      expect(links(placePieces(`In the guide, “${page.title}”.`))).toEqual([[`“${page.title}”`, `guide:${page.id}`]]);
      for (const section of page.sections) expect(section.anchor).toMatch(/^[a-z0-9-]+$/);
    }
  });
});
