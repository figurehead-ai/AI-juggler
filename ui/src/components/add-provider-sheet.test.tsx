/**
 * AJ-E306 / AJ-E1023 / AJ-E3619 vitest — flow (c): Add an app's tool
 * choice (shown when more than one tool is installed). The tools on this
 * computer are radio cards, the first chosen, each saying what is
 * installed (a desktop app its one-at-a-time limit, before it is chosen);
 * the one primary "Continue with <tool>" hands that tool to the Add flow.
 * A tool not installed is never a choice: it is under More tools, with
 * its install page. One whose install couldn't be checked is faded with
 * why, inline (RC-6), and Check again.
 */
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AddProviderSheet } from "../screens/AddProviderSheet";

afterEach(cleanup);

const w = () => window as unknown as Record<string, unknown>;

const INSTALLS = [
  { provider: "claude-code", display_name: "Claude Code", install_url: "https://claude.com/download", status: "installed", version: "2.1.296", binary: "/usr/local/bin/claude", notes: [], verified_against: ["2.0.x", "2.1.x"], kind: "terminal" as const, single_instance_note: null },
  { provider: "fake-desktop", display_name: "Fake Desktop", install_url: "https://example.com", status: "unverified", version: "0.4.0", binary: null, notes: [], verified_against: [], kind: "desktop" as const, single_instance_note: "Single-account app — Juggler tracks, cannot isolate" },
  { provider: "codex", display_name: "Codex", install_url: "https://developers.openai.com/codex", status: "not_installed", version: null, binary: null, notes: [], verified_against: [], kind: "terminal" as const, single_instance_note: null },
];

const cards = () => Array.from(document.body.querySelectorAll<HTMLElement>("[data-testid='provider-card']"));

beforeEach(() => {
  w().__AIJ_PROVIDER_INSTALLS__ = INSTALLS;
});

describe("AJ-E306 flow (c), AJ-E3619 — Add an app's tool choice", () => {
  it("a radio card per tool here, the first chosen, plain words, the desktop limit stated before choosing", async () => {
    render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    const group = screen.getByRole("radiogroup", { name: "Which tool" });
    const radios = within(group).getAllByRole("radio");
    expect(radios).toHaveLength(2);
    expect(radios[0]!.matches(":checked")).toBe(true);
    expect(cards()[0]!.getAttribute("data-kind")).toBe("terminal");
    expect(cards()[1]!.getAttribute("data-kind")).toBe("desktop");
    expect(within(cards()[0]!).getByTestId("provider-state").textContent).toBe("Installed · CLI");
    expect(within(cards()[1]!).getByTestId("provider-state").textContent).toBe("Installed · desktop app");
    for (const card of cards()) expect(card.textContent).not.toMatch(/Terminal|[Vv]erified|features may drift|2\.1\.296/);
    expect(cards()[1]!.textContent).toContain("one session at a time");
    // Each card leads with its tool's own logo (read at run time).
    for (const card of cards()) expect(card.querySelector("[data-testid='tool-logo']")).not.toBeNull();
    expect(screen.getByTestId("provider-continue").textContent).toBe("Continue with Claude Code");
  });

  it("a tool not installed is never a choice: More tools lists it with its install page", async () => {
    render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    expect(document.body.querySelector("[data-provider='codex'] input")).toBeNull();
    const more = screen.getByTestId("add-more-toggle");
    expect(more.textContent).toContain("More tools");
    expect(more.textContent).toContain("1 not on this Mac");
    fireEvent.click(more);
    const row = await screen.findByTestId("provider-install");
    const link = within(row).getByRole("link");
    expect(link.getAttribute("href")).toBe("https://developers.openai.com/codex");
    expect(link.textContent).toContain("Install Codex");
    expect(screen.queryByTestId("provider-continue")).toBeNull();
    fireEvent.click(screen.getByTestId("add-more-back"));
    expect(screen.getByTestId("provider-continue")).toBeTruthy();
  });

  it("no More tools card when nothing is behind it (D-127)", async () => {
    w().__AIJ_PROVIDER_INSTALLS__ = INSTALLS.slice(0, 2);
    render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    expect(screen.queryByTestId("add-more-toggle")).toBeNull();
  });

  it("choosing a card, then Continue, hands that tool on (Req.2); Escape closes; it is a labelled dialog", async () => {
    const onChoose = vi.fn();
    const onClose = vi.fn();
    render(<AddProviderSheet onClose={onClose} onChoose={onChoose} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    expect(screen.getByRole("dialog", { name: "Add an app: which tool?" })).toBeTruthy();
    fireEvent.click(within(cards()[1]!).getByRole("radio"));
    expect(screen.getByTestId("provider-continue").textContent).toBe("Continue with Fake Desktop");
    fireEvent.click(screen.getByTestId("provider-continue"));
    expect(onChoose).toHaveBeenCalledWith("fake-desktop");
    fireEvent.keyDown(window, { key: "Escape" });
    expect(onClose).toHaveBeenCalledOnce();
  });

  it("an install that couldn't be checked: faded, why inline (RC-6), and Check again", async () => {
    w().__AIJ_PROVIDER_INSTALLS__ = [INSTALLS[0], { ...INSTALLS[2], provider: "kimi-code", display_name: "Kimi Code", status: "probe_failed" }];
    render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    const card = cards()[1]!;
    expect(within(card).getByRole("radio").matches(":disabled")).toBe(true);
    const why = within(card).getByTestId("card-why");
    expect(why.textContent).toContain("couldn't check it");
    expect(within(card).getByRole("radio").getAttribute("aria-describedby")).toContain(why.id);
    expect(screen.getByTestId("provider-check-again")).toBeTruthy();
  });
});

describe("AJ-E1023 the tool choice is a real modal dialog (WCAG 2.4.3)", () => {
  it("a parent re-render with a new onClose doesn't pull focus off the card the user is on", async () => {
    const { rerender } = render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    const second = within(cards()[1]!).getByRole("radio");
    second.focus();
    // App passes a fresh arrow on every render (its 15 s clock, session events).
    rerender(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    rerender(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    expect(document.activeElement).toBe(second);
  });

  it("Tab and Shift+Tab stay inside it: from Continue to Close and back", async () => {
    render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    const first = screen.getByTestId("provider-close");
    const last = screen.getByTestId("provider-continue");
    last.focus();
    fireEvent.keyDown(window, { key: "Tab" });
    expect(document.activeElement).toBe(first);
    fireEvent.keyDown(window, { key: "Tab", shiftKey: true });
    expect(document.activeElement).toBe(last);
  });

  it("closing returns focus to what opened it", async () => {
    const opener = document.createElement("button");
    opener.textContent = "Add an app";
    document.body.append(opener);
    opener.focus();
    const view = render(<AddProviderSheet onClose={() => {}} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    expect(document.activeElement).not.toBe(opener);
    view.unmount();
    expect(document.activeElement).toBe(opener);
    opener.remove();
  });

  it("the latest onClose runs on Escape", async () => {
    const first = vi.fn();
    const latest = vi.fn();
    const { rerender } = render(<AddProviderSheet onClose={first} onChoose={() => {}} />);
    await waitFor(() => expect(cards()).toHaveLength(2));
    rerender(<AddProviderSheet onClose={latest} onChoose={() => {}} />);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(first).not.toHaveBeenCalled();
    expect(latest).toHaveBeenCalledOnce();
  });
});
