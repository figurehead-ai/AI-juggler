/**
 * AJ-E3613 (D-117, first run, calm, inside D-126's rich look): a fact
 * about a setup is a note (L1: the quiet info glyph beside ink-2 words,
 * never an amber box); open now is a still teal dot beside muted words;
 * done is a ✓ in the success hue beside ink words; a failed copy is loud
 * once, in its outcome (a red ✕), not on its row too; an App still to
 * sign in is the one L2 (its amber mark beside ink words); Details keeps
 * the app's chevron; Mac access's cards have no edge; while the first
 * check runs a still dot, never a spinner.
 */
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { DesktopRow, FoundRow, FreshRow } from "./FirstRunFoundRow";
import { SetupNote, WhereWeLooked } from "./FirstRunMore";
import { PermissionsStep } from "../components/setup/PermissionsStep";
import type { DiscoveredInfo } from "../types/generated/DiscoveredInfo";
import type { OsPromptInfo } from "../lib/ipc/os-prompts";

afterEach(cleanup);

const NOW = Math.floor(Date.now() / 1000);
const found: DiscoveredInfo = {
  harness: "claude-code",
  path: "/Users/you/.claude",
  origin: "vendor-default",
  set_by: null,
  login: "logged_in",
  bytes: 1000,
  last_used_secs: NOW - 60,
  managed: false,
  notes: [],
  signals: [],
  in_use: ["terminal"],
  inference: { purpose: "Main", purpose_confidence: "found", purpose_rule: "usual-folder", login: "signed-in", login_confidence: "found", login_rule: "sign-in-present", activity: "active", activity_confidence: "found", activity_rule: "newest-conversation", activity_words: "Active this week", keychain_bound: false },
};
const row = (progress?: Parameters<typeof FoundRow>[0]["progress"], live = true) =>
  render(<FoundRow found={found} name="Default" used="Running in a terminal" live={live} toolName="Claude Code" colour="#888" checked={false} disabled={false} progress={progress} onCheck={() => {}} />);

describe("AJ-E3613 — first run's rows, calm", () => {
  it("says open now with a still teal dot beside the row's muted words, never teal words", () => {
    const { container } = row();
    const status = screen.getByTestId("first-run-status");
    expect(status.querySelector(".text-live")).toBeNull();
    const live = status.querySelector("[data-live='true']")!;
    expect(live.textContent).toBe("Running in a terminal");
    expect(live.querySelector(".bg-live")?.className).not.toContain("animate");
    expect(container.querySelector("[class*='border-t']")).toBeNull();
  });

  it("keeps Details behind the app's chevron (D-117 point 3)", () => {
    row();
    const toggle = screen.getByTestId("first-run-details-toggle");
    expect(toggle.querySelector("svg")).not.toBeNull();
    expect(toggle.textContent).not.toContain("▸");
  });

  it("says brought in as a ✓ in the success hue beside ink words", () => {
    row({ state: "done" });
    const done = screen.getByText("Brought in");
    expect(done.className).toContain("text-ink");
    expect(done.className).not.toContain("text-success");
    expect(done.querySelector("svg")?.getAttribute("class")).toContain("text-success");
  });

  it("leaves a failed copy's loud mark to its outcome: the row's words quiet", () => {
    row({ state: "failed", error: "Disk full" });
    expect(screen.getByText("Couldn't bring in").className).not.toContain("text-danger");
    cleanup();
    render(<FreshRow tool="opencode" name="OpenCode" installed="OpenCode is installed" colour="#888" checked={false} disabled={false} progress={{ state: "failed", error: "x" }} onCheck={() => {}} />);
    expect(screen.getByText("Couldn't set up").className).not.toContain("text-danger");
    cleanup();
    render(<DesktopRow profile={{ id: "app:claude-app:design", title: "Claude app · design", certain: false, added: false, tool: "claude-code", path: null, folderName: null, running: true }} colour="#888" checked={false} disabled={false} progress={{ state: "failed", error: "x" }} onCheck={() => {}} />);
    expect(screen.getByText("Couldn't bring in").className).not.toContain("text-danger");
    expect(screen.getByTestId("first-run-status").querySelector(".text-live")).toBeNull();
  });
});

describe("AJ-E3613 — notes, never amber", () => {
  it("draws a fact about a setup as a note: L1, the muted glyph, ink-2 words, no amber", () => {
    render(<SetupNote block testId="note">Codex itself isn't installed yet.</SetupNote>);
    const note = screen.getByTestId("note");
    expect(note.dataset.tone).toBe("note");
    expect(note.dataset.level).toBe("1");
    expect(note.className).toContain("text-ink-2");
    expect(note.className).not.toMatch(/warning|border/);
    expect(note.querySelector("svg")?.getAttribute("class")).toContain("text-muted");
  });

  it("says a place the scan only partly checked as a note", () => {
    render(<WhereWeLooked probes={[{ id: "other", label: "Other folders", health: "partial", detail: "2 found", reason: "one couldn't be read" }, { id: "desktop", label: "Desktop apps", health: "failed", detail: "—", reason: null }]} />);
    fireEvent.click(screen.getByRole("button", { name: "Where we looked" }));
    const list = screen.getByTestId("first-run-looked-list");
    expect([...list.querySelectorAll("[data-tone='note']")].map((note) => note.textContent)).toEqual(["Partly checked: one couldn't be read", "Couldn't check"]);
    expect(list.querySelector(".text-warning, .text-danger")).toBeNull();
  });
});

const prompt = (status: string): OsPromptInfo => ({
  id: "accessibility",
  title: "Jump to a session's own window",
  why: "Brings the right window forward.",
  system_says: "“AI Juggler” would like to control this computer.",
  click: "Open System Settings",
  if_declined: "You pick the window yourself.",
  offered_again: "",
  needed: true,
  status,
  primed: false,
  change_later: "System Settings › Privacy & Security",
  background: "waits",
  never_shown: false,
  dialog_follows: true,
  places: [],
  dialog: null,
});

describe("AJ-E3613 — Mac access, calm", () => {
  it("draws each card on its tone with no edge, and Allowed as a ✓ beside ink words", () => {
    render(<PermissionsStep prompts={[prompt("allowed")]} setPrompts={() => {}} />);
    const card = screen.getByTestId("setup-permission-accessibility");
    expect(card.className).not.toContain("inset-ring");
    const allowed = screen.getByTestId("setup-permission-accessibility-allowed");
    expect(allowed.className).toContain("text-ink");
    expect(allowed.className).not.toContain("text-success");
    expect(allowed.querySelector("svg")?.getAttribute("class")).toContain("text-success");
  });
});
