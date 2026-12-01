/**
 * AJ-E3619 rank 16 (D-126 batch 3): "Bring in this folder?" lists what
 * it copies and what it never touches. The import keeps the sign-in back
 * (AJ-E1521): a kept-back entry is under Never touched, never under
 * Copied, even when an inspection lists it among the folder's entries.
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { carryOf, FolderStep, keptBackWords } from "./FirstRunFolderStep";
import type { SourceInspectInfo } from "../types/generated/SourceInspectInfo";

const SIGN_IN = ".credentials.json (your sign-in — it stays with the original; this account signs in once)";
const INSPECT: SourceInspectInfo = {
  total_bytes: 46_000_000,
  file_count: 128,
  folders: [
    { name: "projects/", bytes: 40_000_000 },
    { name: "settings.json", bytes: 60 },
    { name: ".credentials.json", bytes: 40 },
  ],
  truncated: false,
  ceiling_bytes: 2_147_483_648,
  is_config: true,
  already_managed: false,
  login: "logged_in",
  keychain_bound: false,
  kept_back: [],
};

afterEach(() => {
  cleanup();
  Reflect.deleteProperty(window, "__AIJ_SOURCE_INSPECT__");
});

describe("AJ-E3619 rank 16: what it copies and what it never touches", () => {
  it("a kept-back entry renders under Never touched, never in the Copied list", async () => {
    Object.assign(window, { __AIJ_SOURCE_INSPECT__: { ...INSPECT, kept_back: [SIGN_IN] } });
    render(<FolderStep path="/Users/dev/.claude-work" provider="claude-code" toolName="Claude Code" onBack={() => null} onPickAgain={() => null} onAddFresh={() => null} onImported={() => null} onDone={() => null} />);
    const carry = await screen.findByTestId("source-breakdown");
    const copied = within(carry).getByText("Copied").closest("div")!;
    expect(copied.textContent).toContain("settings.json");
    expect(copied.textContent).not.toContain(".credentials.json");
    expect(copied.textContent).not.toContain("sign-in");
    const never = within(carry).getByText("Never touched").closest("div")!;
    expect(never.textContent).toContain("The original folder");
    expect(never.textContent).toContain("Your sign-in (.credentials.json)");
  });

  it("the lists from an inspection: the five largest copied with sizes; the Keychain's sign-in never touched", () => {
    const many = { ...INSPECT, keychain_bound: true, folders: ["a", "b", "c", "d", "e", "f"].map((name, at) => ({ name, bytes: 1000 - at })) };
    const { copied, never } = carryOf(many);
    expect(copied).toHaveLength(5);
    expect(copied[0]).toBe("a · 1 KB");
    expect(never).toEqual(["The original folder", "Its sign-in, in the macOS Keychain"]);
  });

  it("a kept-back note reads as its why, the file's name after it", () => {
    expect(keptBackWords(SIGN_IN)).toEqual({ name: ".credentials.json", words: "Your sign-in (.credentials.json)" });
    expect(keptBackWords("odd note")).toEqual({ name: "odd note", words: "odd note" });
  });
});
